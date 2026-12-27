use std::collections::{HashMap, HashSet};
use crate::builder::paper::Paper;
use crate::builder::part::{
    FieldType, Part, OWN_FLAG_ACYCLIC, OWN_FLAG_CYCLE_CAPABLE, OWN_FLAG_UNIQUE,
};
#[derive(Debug, Clone)]
pub struct MemSynthConfig {
    pub enable_scalarization: bool,
    pub enable_colored_stacks: bool,
    pub enable_regions: bool,
    pub enable_acyclicity: bool,
    pub enable_fbip_reuse: bool,
    pub max_colored_stacks: u8,
}
impl Default for MemSynthConfig {
    fn default() -> Self {
        Self {
            enable_scalarization: true,
            enable_colored_stacks: true,
            enable_regions: true,
            enable_acyclicity: true,
            enable_fbip_reuse: true,
            max_colored_stacks: 4,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemSynthStats {
    pub scalarized: usize,
    pub stack_allocated: usize,
    pub region_allocated: usize,
    pub acyclic_owned: usize,
    pub cycle_capable_owned: usize,
    pub reused_slots: usize,
    pub regions_inserted: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapeKind {
    Local,
    CallerRegion,
    Escaping,
}
#[derive(Debug, Clone)]
struct AllocSite {
    index: usize,
    escape: EscapeKind,
    local_name: Option<String>,
    _struct_name: Option<String>,
    size_bytes: u64,
    start: usize,
    end: usize,
    stack_color: u8,
}
pub fn synthesize_memory(paper: &mut Paper, cfg: MemSynthConfig) -> MemSynthStats {
    let mut stats = MemSynthStats::default();
    if paper.parts.is_empty() {
        return stats;
    }
    let cycle_capable_structs = if cfg.enable_acyclicity {
        find_cycle_capable_structs(&paper.parts)
    } else {
        HashSet::new()
    };
    let mut sites = collect_and_classify_allocs(&paper.parts);
    if cfg.enable_colored_stacks {
        assign_stack_colors(&mut sites, cfg.max_colored_stacks.max(1));
    }
    let mut needs_region = false;
    let mut site_by_idx: HashMap<usize, AllocSite> = HashMap::new();
    for s in &sites {
        site_by_idx.insert(s.index, s.clone());
    }
    let mut new_parts = Vec::with_capacity(paper.parts.len() + 4);
    let mut last_dropped_class: Option<u16> = None;
    let mut class_ids: HashMap<String, u16> = HashMap::new();
    let mut next_class_id: u16 = 1;
    for (idx, part) in paper.parts.iter().cloned().enumerate() {
        if let Some(site) = site_by_idx.get(&idx) {
            match part {
                Part::AllocStruct(ref name) => {
                    let is_cycle_capable = cycle_capable_structs.contains(name);
                    match site.escape {
                        EscapeKind::Local if cfg.enable_scalarization => {
                            new_parts.push(Part::AllocStackStruct(name.clone()));
                            stats.scalarized += 1;
                            continue;
                        }
                        EscapeKind::Local | EscapeKind::CallerRegion if cfg.enable_regions => {
                            needs_region = true;
                            new_parts.push(Part::RegionAlloc {
                                region: 0,
                                size: site.size_bytes.max(64),
                                align: 8,
                            });
                            stats.region_allocated += 1;
                            continue;
                        }
                        _ => {
                            let class_id = *class_ids.entry(name.clone()).or_insert_with(|| {
                                let id = next_class_id;
                                next_class_id = next_class_id.saturating_add(1);
                                id
                            });
                            let mut flags = if is_cycle_capable {
                                stats.cycle_capable_owned += 1;
                                OWN_FLAG_CYCLE_CAPABLE
                            } else {
                                stats.acyclic_owned += 1;
                                OWN_FLAG_ACYCLIC
                            };
                            if site.local_name.is_some() {
                                flags |= OWN_FLAG_UNIQUE;
                            }
                            if cfg.enable_fbip_reuse && last_dropped_class == Some(class_id) {
                                new_parts.push(Part::OwnReuse);
                                last_dropped_class = None;
                                stats.reused_slots += 1;
                            } else {
                                new_parts.push(Part::OwnAlloc { class_id, flags });
                            }
                            continue;
                        }
                    }
                }
                Part::DataStackAlloc { size, align, .. } if cfg.enable_colored_stacks => {
                    new_parts.push(Part::DataStackAlloc {
                        stack_id: site.stack_color,
                        size,
                        align,
                    });
                    stats.stack_allocated += 1;
                    continue;
                }
                Part::AllocRaw { size, align } if cfg.enable_regions && site.escape != EscapeKind::Escaping => {
                    needs_region = true;
                    new_parts.push(Part::RegionAlloc {
                        region: 0,
                        size: size as u64,
                        align: align.min(u16::MAX as usize) as u16,
                    });
                    stats.region_allocated += 1;
                    continue;
                }
                _ => {}
            }
        }
        if matches!(part, Part::OwnDrop) {
            last_dropped_class = Some(1);
        } else if matches!(part, Part::ReturnInteger | Part::ReturnVoid | Part::Halt) && needs_region {
            new_parts.push(Part::RegionExit(0));
            new_parts.push(part);
            continue;
        }
        new_parts.push(part);
    }
    if needs_region && cfg.enable_regions {
        new_parts.insert(0, Part::RegionEnter(0));
        if !matches!(new_parts.last(), Some(Part::RegionExit(0))) {
            new_parts.push(Part::RegionExit(0));
        }
        stats.regions_inserted += 1;
    }
    paper.parts = new_parts;
    stats
}
fn collect_and_classify_allocs(parts: &[Part]) -> Vec<AllocSite> {
    let mut struct_sizes: HashMap<String, u64> = HashMap::new();
    for p in parts {
        if let Part::DefineStruct { name, size, .. } = p {
            struct_sizes.insert(name.clone(), *size as u64);
        }
    }
    let mut sites = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let (struct_name, size_bytes) = match part {
            Part::AllocStruct(name) => {
                (Some(name.clone()), *struct_sizes.get(name).unwrap_or(&64))
            }
            Part::AllocRaw { size, .. } => (None, *size as u64),
            Part::DataStackAlloc { size, .. } => (None, *size as u64),
            _ => continue,
        };
        let mut local_name = None;
        let mut end = i + 1;
        let mut escape = EscapeKind::Local;
        if let Some(Part::StoreLocal(name)) = parts.get(i + 1) {
            local_name = Some(name.clone());
            for (j, next) in parts.iter().enumerate().skip(i + 2) {
                match next {
                    Part::PushLocal(n) if n == name => {
                        end = j;
                        if matches!(
                            parts.get(j + 1),
                            Some(Part::StoreGlobal(_)) | Some(Part::Throw)
                        ) {
                            escape = EscapeKind::Escaping;
                        } else if matches!(
                            parts.get(j + 1),
                            Some(Part::ReturnInteger) | Some(Part::ReturnVoid)
                        ) {
                            escape = EscapeKind::CallerRegion;
                        } else if matches!(
                            parts.get(j + 1),
                            Some(Part::SetStructField { .. }) | Some(Part::StorePtr(_))
                        ) {
                            // Conservative escape check: storing a region pointer into another
                            // object/address whose lifetime may exceed this region promotes it.
                            escape = EscapeKind::Escaping;
                        }
                    }
                    Part::StoreLocal(n) if n == name => break,
                    _ => {}
                }
            }
        } else if matches!(parts.get(i + 1), Some(Part::StoreGlobal(_))) {
            escape = EscapeKind::Escaping;
        } else if matches!(
            parts.get(i + 1),
            Some(Part::ReturnInteger) | Some(Part::ReturnVoid)
        ) {
            escape = EscapeKind::CallerRegion;
        }
        sites.push(AllocSite {
            index: i,
            escape,
            local_name,
            _struct_name: struct_name,
            size_bytes,
            start: i,
            end,
            stack_color: 0,
        });
    }
    sites
}
fn assign_stack_colors(sites: &mut [AllocSite], max_colors: u8) {
    let n = sites.len();
    for i in 0..n {
        if sites[i].escape == EscapeKind::Escaping {
            continue;
        }
        let mut used = vec![false; max_colors as usize];
        for j in 0..i {
            if sites[j].escape == EscapeKind::Escaping {
                continue;
            }
            if sites[j].start <= sites[i].end && sites[i].start <= sites[j].end {
                let c = sites[j].stack_color as usize;
                if c < used.len() {
                    used[c] = true;
                }
            }
        }
        let color = used.iter().position(|&u| !u).unwrap_or(0) as u8;
        sites[i].stack_color = color % max_colors;
    }
}
fn find_cycle_capable_structs(parts: &[Part]) -> HashSet<String> {
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for part in parts {
        if let Part::DefineStruct { name, fields, .. } = part {
            let entry = adj.entry(name.clone()).or_default();
            for f in fields {
                if let FieldType::NestedStruct(target) = &f.ty {
                    entry.push(target.clone());
                }
            }
        }
    }
    struct Tarjan<'a> {
        adj: &'a HashMap<String, Vec<String>>,
        index: usize,
        indices: HashMap<String, usize>,
        lowlink: HashMap<String, usize>,
        on_stack: HashSet<String>,
        stack: Vec<String>,
        cyclic: HashSet<String>,
    }
    impl<'a> Tarjan<'a> {
        fn strongconnect(&mut self, v: &str) {
            let idx = self.index;
            self.index += 1;
            self.indices.insert(v.to_string(), idx);
            self.lowlink.insert(v.to_string(), idx);
            self.stack.push(v.to_string());
            self.on_stack.insert(v.to_string());
            if let Some(neighbors) = self.adj.get(v) {
                for w in neighbors {
                    if !self.indices.contains_key(w) {
                        self.strongconnect(w);
                        let low_w = self.lowlink[w];
                        let low_v = self.lowlink.get_mut(v).unwrap();
                        if low_w < *low_v {
                            *low_v = low_w;
                        }
                    } else if self.on_stack.contains(w) {
                        let idx_w = self.indices[w];
                        let low_v = self.lowlink.get_mut(v).unwrap();
                        if idx_w < *low_v {
                            *low_v = idx_w;
                        }
                    }
                }
            }
            if self.lowlink[v] == self.indices[v] {
                let mut scc = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack.remove(&w);
                    scc.push(w.clone());
                    if w == v {
                        break;
                    }
                }
                if scc.len() > 1 {
                    for node in scc {
                        self.cyclic.insert(node);
                    }
                } else if let Some(single) = scc.first() {
                    if let Some(neighbors) = self.adj.get(single) {
                        if neighbors.iter().any(|w| w == single) {
                            self.cyclic.insert(single.clone());
                        }
                    }
                }
            }
        }
    }
    let mut t = Tarjan {
        adj: &adj,
        index: 0,
        indices: HashMap::new(),
        lowlink: HashMap::new(),
        on_stack: HashSet::new(),
        stack: Vec::new(),
        cyclic: HashSet::new(),
    };
    let keys: Vec<String> = adj.keys().cloned().collect();
    for k in keys {
        if !t.indices.contains_key(&k) {
            t.strongconnect(&k);
        }
    }
    t.cyclic
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::part::{Size, StructField};
    #[test]
    fn test_mem_synth_all_tiers() {
        let mut paper = Paper::new(
            "mem_synth_test",
            vec![
                Part::DefineStruct {
                    name: "Point".to_string(),
                    size: 16,
                    align: 8,
                    fields: vec![
                        StructField::new("x", FieldType::Integer(Size::S64), 0),
                        StructField::new("y", FieldType::Integer(Size::S64), 8),
                    ],
                },
                Part::DefineStruct {
                    name: "Node".to_string(),
                    size: 16,
                    align: 8,
                    fields: vec![StructField::new(
                        "next",
                        FieldType::NestedStruct("Node".to_string()),
                        0,
                    )],
                },
                Part::AllocStruct("Point".to_string()),
                Part::StoreLocal("p".to_string()),
                Part::AllocStruct("Node".to_string()),
                Part::StoreLocal("n".to_string()),
                Part::PushLocal("n".to_string()),
                Part::StoreGlobal("g".to_string()),
                Part::AllocRaw { size: 32, align: 8 },
                Part::StoreLocal("buf".to_string()),
                Part::ReturnVoid,
            ],
        );
        let stats = synthesize_memory(&mut paper, MemSynthConfig::default());
        assert_eq!(stats.scalarized, 1);
        assert_eq!(stats.cycle_capable_owned, 1);
        assert_eq!(stats.region_allocated, 1);
        assert_eq!(stats.regions_inserted, 1);
        assert!(matches!(paper.parts.first(), Some(Part::RegionEnter(0))));
        assert!(paper.parts.iter().any(|p| matches!(p, Part::AllocStackStruct(n) if n == "Point")));
        assert!(paper.parts.iter().any(|p| matches!(p, Part::OwnAlloc { flags, .. } if flags & OWN_FLAG_CYCLE_CAPABLE != 0)));
    }
}

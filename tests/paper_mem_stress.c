#include <assert.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
extern uint64_t __iris_std_region_enter(uint16_t region_id);
extern uint64_t __iris_std_region_alloc(uint16_t region_id, uint64_t size, uint16_t align);
extern void     __iris_std_region_exit(uint16_t region_id);
extern uint64_t __iris_std_own_alloc(uint16_t class_id, uint8_t flags, size_t payload_bytes);
extern void     __iris_std_own_dup(uint64_t ptr);
extern void     __iris_std_own_drop(uint64_t ptr);
extern uint64_t __iris_std_own_reuse(uint64_t ptr, uint16_t class_id, uint8_t flags, size_t payload_bytes);
extern uint64_t __iris_std_weak_ref(uint64_t target_ptr);
extern uint64_t __iris_std_weak_load(uint64_t weak_ptr);
typedef struct CycNode {
    struct CycNode *peer;
    uint64_t tag;
} CycNode;
static void *mt_region_worker(void *arg) {
    uint16_t rid = (uint16_t)((uintptr_t)arg & 0x3F);
    for (int i = 0; i < 200000; i++) {
        __iris_std_region_enter(rid);
        uint64_t p = __iris_std_region_alloc(rid, 128, 8);
        assert(p != 0);
        __iris_std_region_exit(rid);
    }
    return NULL;
}
#define FLAG_ACYCLIC       (1u << 0)
#define FLAG_UNIQUE        (1u << 1)
#define FLAG_CYCLE_CAPABLE (1u << 2)
int main(void) {
    for (int i = 0; i < 2000000; i++) {
        uint64_t saved = __iris_std_region_enter(0);
        uint64_t p = __iris_std_region_alloc(0, 64, 8);
        assert(p != 0);
        (void)saved;
        __iris_std_region_exit(0);
    }
    printf("PASS: region loop churn (2M iters)\n");
    uint64_t ptr = __iris_std_own_alloc(1, FLAG_ACYCLIC | FLAG_UNIQUE, 32);
    assert(ptr != 0);
    for (int i = 0; i < 500000; i++) {
        uint64_t next = __iris_std_own_reuse(ptr, 1, FLAG_ACYCLIC | FLAG_UNIQUE, 32);
        assert(next == ptr);
        ptr = next;
    }
    __iris_std_own_drop(ptr);
    printf("PASS: Tier-3 slab alloc/reuse/drop (500K iters)\n");
    for (int i = 0; i < 1000; i++) {
        uint64_t node = __iris_std_own_alloc(2, FLAG_CYCLE_CAPABLE, 16);
        assert(node != 0);
        __iris_std_own_dup(node);
        __iris_std_own_drop(node);
        __iris_std_own_drop(node);
    }
    printf("PASS: Tier-4 suspect buffer cycle-capable path\n");
    uint64_t target = __iris_std_own_alloc(1, FLAG_ACYCLIC, 24);
    assert(target != 0);
    uint64_t weak = __iris_std_weak_ref(target);
    assert(__iris_std_weak_load(weak) == target);
    __iris_std_own_drop(target);
    assert(__iris_std_weak_load(weak) == 0);
    printf("PASS: WeakRef/WeakLoad auto-clear on rc == 0\n");
    for (int i = 0; i < 100000; i++) {
        __iris_std_region_enter(1);
        CycNode *a = (CycNode *)(uintptr_t)__iris_std_region_alloc(1, sizeof(CycNode), 8);
        CycNode *b = (CycNode *)(uintptr_t)__iris_std_region_alloc(1, sizeof(CycNode), 8);
        a->peer = b; b->peer = a;
        a->tag = (uint64_t)i; b->tag = (uint64_t)i + 1;
        __iris_std_region_exit(1);
    }
    printf("PASS: Tier-2 region cyclic subgraph O(1) exit (100K pairs)\n");
    for (int i = 0; i < 10; i++) {
        uint64_t big = __iris_std_own_alloc(0, FLAG_ACYCLIC, 100ULL * 1024ULL * 1024ULL);
        assert(big != 0);
        ((uint8_t *)(uintptr_t)big)[0] = 42;
        __iris_std_own_drop(big);
    }
    printf("PASS: dynamic huge array mmap/munmap (10 x 100MB)\n");
    pthread_t threads[4];
    for (uintptr_t t = 0; t < 4; t++) {
        assert(pthread_create(&threads[t], NULL, mt_region_worker, (void *)(t + 2)) == 0);
    }
    for (int t = 0; t < 4; t++) {
        assert(pthread_join(threads[t], NULL) == 0);
    }
    printf("PASS: multi-threaded concurrent region churn (4 threads x 200K)\n");
    return 0;
}

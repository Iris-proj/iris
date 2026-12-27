#define _GNU_SOURCE
#include "iris_std.h"
#define IRIS_NIL 0x7FF800000000DEADULL
#include <math.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <time.h>
#include <stdio.h>
#include <stdlib.h>
#include <ctype.h>
#include <locale.h>
#include <sys/mman.h>
double __iris_std_math_abs(double val) {
    return fabs(val);
}
int64_t __iris_std_math_abs_i64(int64_t val) {
    return val < 0 ? -val : val;
}
double __iris_std_math_sqrt(double val) {
    return sqrt(val);
}
double __iris_std_math_sin(double val) {
    return sin(val);
}
double __iris_std_math_cos(double val) {
    return cos(val);
}
double __iris_std_math_pow(double base, double exp) {
    return pow(base, exp);
}
double __iris_std_math_floor(double val) {
    return floor(val);
}
double __iris_std_math_ceil(double val) {
    return ceil(val);
}
double __iris_std_math_min(double a, double b) {
    return (a < b) ? a : b;
}
double __iris_std_math_max(double a, double b) {
    return (a > b) ? a : b;
}
int64_t __iris_std_math_min_i64(int64_t a, int64_t b) {
    return (a < b) ? a : b;
}
int64_t __iris_std_math_max_i64(int64_t a, int64_t b) {
    return (a > b) ? a : b;
}
double __iris_std_math_fma(double a, double b, double c) {
    return fma(a, b, c);
}
static inline int is_float_bits(uint64_t v) {
    uint64_t exp = (v >> 52) & 0x7FF;
    return exp > 0 && exp < 0x7FF;
}
static inline double to_double_val(uint64_t v) {
    if (is_float_bits(v)) {
        double d;
        memcpy(&d, &v, sizeof(double));
        return d;
    }
    return (double)(int64_t)v;
}
static inline uint64_t from_double_val(double d) {
    uint64_t u;
    memcpy(&u, &d, sizeof(uint64_t));
    return u;
}
uint64_t __iris_std_arith_add(uint64_t a, uint64_t b) {
    if (is_float_bits(a) || is_float_bits(b)) {
        return from_double_val(to_double_val(a) + to_double_val(b));
    }
    return (uint64_t)((int64_t)a + (int64_t)b);
}
uint64_t __iris_std_arith_sub(uint64_t a, uint64_t b) {
    if (is_float_bits(a) || is_float_bits(b)) {
        return from_double_val(to_double_val(a) - to_double_val(b));
    }
    return (uint64_t)((int64_t)a - (int64_t)b);
}
uint64_t __iris_std_arith_mul(uint64_t a, uint64_t b) {
    if (is_float_bits(a) || is_float_bits(b)) {
        return from_double_val(to_double_val(a) * to_double_val(b));
    }
    return (uint64_t)((int64_t)a * (int64_t)b);
}
uint64_t __iris_std_arith_div(uint64_t a, uint64_t b) {
    return from_double_val(to_double_val(a) / to_double_val(b));
}
uint64_t __iris_std_arith_idiv(uint64_t a, uint64_t b) {
    if (is_float_bits(a) || is_float_bits(b)) {
        return from_double_val(floor(to_double_val(a) / to_double_val(b)));
    }
    if ((int64_t)b == 0) return 0;
    return (uint64_t)((int64_t)a / (int64_t)b);
}
uint64_t __iris_std_arith_mod(uint64_t a, uint64_t b) {
    if (is_float_bits(a) || is_float_bits(b)) {
        double da = to_double_val(a), db = to_double_val(b);
        return from_double_val(da - floor(da / db) * db);
    }
    if ((int64_t)b == 0) return 0;
    int64_t ia = (int64_t)a, ib = (int64_t)b;
    int64_t m = ia % ib;
    if ((m > 0 && ib < 0) || (m < 0 && ib > 0)) m += ib;
    return (uint64_t)m;
}
void __iris_std_mem_copy(uint64_t dst, uint64_t src, size_t bytes) {
    if (dst != 0 && src != 0 && bytes > 0) {
        memcpy((void *)(uintptr_t)dst, (const void *)(uintptr_t)src, bytes);
    }
}
void __iris_std_mem_set(uint64_t dst, uint8_t val, size_t bytes) {
    if (dst != 0 && bytes > 0) {
        memset((void *)(uintptr_t)dst, (int)val, bytes);
    }
}
int32_t __iris_std_mem_compare(uint64_t a, uint64_t b, size_t bytes) {
    if (a == b || bytes == 0) return 0;
    if (a == 0) return -1;
    if (b == 0) return 1;
    return memcmp((const void *)(uintptr_t)a, (const void *)(uintptr_t)b, bytes);
}
#define STACK0_SIZE (256 * 1024 * 1024)
#define STACK1_SIZE (256 * 1024 * 1024)
#define STACK2_SIZE (16 * 1024 * 1024)
#define STACK3_SIZE (8 * 1024 * 1024)
static uint8_t s_stack0[STACK0_SIZE] __attribute__((aligned(64)));
static uint8_t s_stack1[STACK1_SIZE] __attribute__((aligned(64)));
static uint8_t s_stack2[STACK2_SIZE] __attribute__((aligned(64)));
static uint8_t s_stack3[STACK3_SIZE] __attribute__((aligned(64)));
static size_t s_top0 = 0;
static size_t s_top1 = 0;
static size_t s_top2 = 0;
static size_t s_top3 = 0;
uint64_t __iris_std_stack_alloc(uint8_t stack_id, size_t bytes, size_t align) {
    if (align == 0) align = 8;
    uint8_t *base;
    size_t *top_ptr;
    size_t limit;
    switch (stack_id) {
        case 0: base = s_stack0; top_ptr = &s_top0; limit = STACK0_SIZE; break;
        case 1: base = s_stack1; top_ptr = &s_top1; limit = STACK1_SIZE; break;
        case 2: base = s_stack2; top_ptr = &s_top2; limit = STACK2_SIZE; break;
        default: base = s_stack3; top_ptr = &s_top3; limit = STACK3_SIZE; break;
    }
    size_t current = *top_ptr;
    size_t aligned = (current + align - 1) & ~(align - 1);
    if (aligned + bytes > limit) {
        return 0;
    }
    *top_ptr = aligned + bytes;
    return (uint64_t)(uintptr_t)(base + aligned);
}
uint64_t __iris_std_stack_top(uint8_t stack_id) {
    switch (stack_id) {
        case 0: return (uint64_t)(uintptr_t)(s_stack0 + s_top0);
        case 1: return (uint64_t)(uintptr_t)(s_stack1 + s_top1);
        case 2: return (uint64_t)(uintptr_t)(s_stack2 + s_top2);
        default: return (uint64_t)(uintptr_t)(s_stack3 + s_top3);
    }
}
void __iris_std_stack_set_top(uint8_t stack_id, uint64_t target_top) {
    uint8_t *base;
    size_t *top_ptr;
    size_t limit;
    switch (stack_id) {
        case 0: base = s_stack0; top_ptr = &s_top0; limit = STACK0_SIZE; break;
        case 1: base = s_stack1; top_ptr = &s_top1; limit = STACK1_SIZE; break;
        case 2: base = s_stack2; top_ptr = &s_top2; limit = STACK2_SIZE; break;
        default: base = s_stack3; top_ptr = &s_top3; limit = STACK3_SIZE; break;
    }
    uintptr_t ptr = (uintptr_t)target_top;
    uintptr_t base_ptr = (uintptr_t)base;
    if (ptr >= base_ptr && ptr <= base_ptr + limit) {
        *top_ptr = (size_t)(ptr - base_ptr);
    }
}
void __iris_std_stack_reset(uint8_t stack_id) {
    switch (stack_id) {
        case 0: s_top0 = 0; break;
        case 1: s_top1 = 0; break;
        case 2: s_top2 = 0; break;
        default: s_top3 = 0; break;
    }
}
typedef struct FlatVecHeader {
    uint64_t capacity;
    uint64_t length;
    uint64_t elem_size;
} FlatVecHeader;
uint64_t __iris_std_vec_alloc(size_t elem_size, size_t initial_cap) {
    if (elem_size == 0) elem_size = 8;
    if (initial_cap == 0) initial_cap = 8;
    size_t total_bytes = sizeof(FlatVecHeader) + (elem_size * initial_cap);
    uint64_t ptr = __iris_std_stack_alloc(1, total_bytes, 8);
    if (ptr == 0) return 0;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)ptr;
    hdr->capacity = (uint64_t)initial_cap;
    hdr->length = 0;
    hdr->elem_size = (uint64_t)elem_size;
    return ptr;
}
void __iris_std_vec_push(uint64_t vec_ptr, uint64_t val) {
    if (vec_ptr == 0) return;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)vec_ptr;
    if (hdr->length >= hdr->capacity) {
        size_t new_cap = hdr->capacity * 2;
        size_t new_bytes = sizeof(FlatVecHeader) + (hdr->elem_size * new_cap);
        uint64_t new_ptr = __iris_std_stack_alloc(1, new_bytes, 8);
        if (new_ptr != 0) {
            FlatVecHeader *new_hdr = (FlatVecHeader *)(uintptr_t)new_ptr;
            new_hdr->capacity = new_cap;
            new_hdr->length = hdr->length;
            new_hdr->elem_size = hdr->elem_size;
            memcpy((void *)(uintptr_t)(new_ptr + sizeof(FlatVecHeader)),
                   (const void *)(uintptr_t)(vec_ptr + sizeof(FlatVecHeader)),
                   hdr->length * hdr->elem_size);
            hdr = new_hdr;
        }
    }
    uint8_t *data = (uint8_t *)(uintptr_t)(vec_ptr + sizeof(FlatVecHeader));
    size_t offset = hdr->length * hdr->elem_size;
    if (hdr->elem_size == 1) {
        data[offset] = (uint8_t)val;
    } else if (hdr->elem_size == 2) {
        *(uint16_t *)(data + offset) = (uint16_t)val;
    } else if (hdr->elem_size == 4) {
        *(uint32_t *)(data + offset) = (uint32_t)val;
    } else {
        *(uint64_t *)(data + offset) = val;
    }
    hdr->length++;
}
uint64_t __iris_std_vec_pop(uint64_t vec_ptr) {
    if (vec_ptr == 0) return 0;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)vec_ptr;
    if (hdr->length == 0) return 0;
    hdr->length--;
    uint8_t *data = (uint8_t *)(uintptr_t)(vec_ptr + sizeof(FlatVecHeader));
    size_t offset = hdr->length * hdr->elem_size;
    if (hdr->elem_size == 1) return (uint64_t)data[offset];
    if (hdr->elem_size == 2) return (uint64_t)*(uint16_t *)(data + offset);
    if (hdr->elem_size == 4) return (uint64_t)*(uint32_t *)(data + offset);
    return *(uint64_t *)(data + offset);
}
uint64_t __iris_std_vec_get(uint64_t vec_ptr, size_t index) {
    if (vec_ptr == 0) return 0;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)vec_ptr;
    if (index >= hdr->length) return 0;
    uint8_t *data = (uint8_t *)(uintptr_t)(vec_ptr + sizeof(FlatVecHeader));
    size_t offset = index * hdr->elem_size;
    if (hdr->elem_size == 1) return (uint64_t)data[offset];
    if (hdr->elem_size == 2) return (uint64_t)*(uint16_t *)(data + offset);
    if (hdr->elem_size == 4) return (uint64_t)*(uint32_t *)(data + offset);
    return *(uint64_t *)(data + offset);
}
void __iris_std_vec_set(uint64_t vec_ptr, size_t index, uint64_t val) {
    if (vec_ptr == 0) return;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)vec_ptr;
    if (index >= hdr->length) return;
    uint8_t *data = (uint8_t *)(uintptr_t)(vec_ptr + sizeof(FlatVecHeader));
    size_t offset = index * hdr->elem_size;
    if (hdr->elem_size == 1) *(uint8_t *)(data + offset) = (uint8_t)val;
    else if (hdr->elem_size == 2) *(uint16_t *)(data + offset) = (uint16_t)val;
    else if (hdr->elem_size == 4) *(uint32_t *)(data + offset) = (uint32_t)val;
    else *(uint64_t *)(data + offset) = val;
}
size_t __iris_std_vec_len(uint64_t vec_ptr) {
    if (vec_ptr == 0) return 0;
    FlatVecHeader *hdr = (FlatVecHeader *)(uintptr_t)vec_ptr;
    return (size_t)hdr->length;
}
typedef struct FlatStrHeader {
    uint64_t len;
    uint64_t hash;
} FlatStrHeader;
static uint64_t fnv1a_hash(const char *s, size_t len) {
    uint64_t h = 14695981039346656037ULL;
    size_t i;
    for (i = 0; i < len; i++) {
        h ^= (uint8_t)s[i];
        h *= 1099511628211ULL;
    }
    return h;
}
uint64_t __iris_std_str_alloc(const char *bytes, size_t len) {
    size_t total_bytes = sizeof(FlatStrHeader) + len + 1;
    uint64_t ptr = __iris_std_stack_alloc(0, total_bytes, 8);
    if (ptr == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)ptr;
    hdr->len = (uint64_t)len;
    hdr->hash = (bytes != NULL) ? fnv1a_hash(bytes, len) : 0;
    char *dest = (char *)(uintptr_t)(ptr + sizeof(FlatStrHeader));
    if (len > 0 && bytes != NULL) {
        memcpy(dest, bytes, len);
    }
    dest[len] = '\0';
    return ptr;
}
uint64_t __iris_std_str_concat(uint64_t s1, uint64_t s2) {
    if (s1 == 0) return s2;
    if (s2 == 0) return s1;
    FlatStrHeader *h1 = (FlatStrHeader *)(uintptr_t)s1;
    FlatStrHeader *h2 = (FlatStrHeader *)(uintptr_t)s2;
    size_t l1 = (size_t)h1->len;
    size_t l2 = (size_t)h2->len;
    size_t new_len = l1 + l2;
    size_t total_bytes = sizeof(FlatStrHeader) + new_len + 1;
    uint64_t ptr = __iris_std_stack_alloc(0, total_bytes, 8);
    if (ptr == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)ptr;
    hdr->len = (uint64_t)new_len;
    char *dest = (char *)(uintptr_t)(ptr + sizeof(FlatStrHeader));
    const char *b1 = (const char *)(uintptr_t)(s1 + sizeof(FlatStrHeader));
    const char *b2 = (const char *)(uintptr_t)(s2 + sizeof(FlatStrHeader));
    memcpy(dest, b1, l1);
    memcpy(dest + l1, b2, l2);
    dest[new_len] = '\0';
    hdr->hash = fnv1a_hash(dest, new_len);
    return ptr;
}
uint64_t __iris_std_str_sub(uint64_t s, int64_t i, int64_t j) {
    if (s == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
    int64_t slen = (int64_t)hdr->len;
    if (i < 0) i = slen + i + 1;
    if (i < 1) i = 1;
    if (j < 0) j = slen + j + 1;
    if (j > slen) j = slen;
    if (i > j || i > slen) {
        return __iris_std_str_alloc("", 0);
    }
    int64_t start = i - 1;
    int64_t len = j - i + 1;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader) + start);
    return __iris_std_str_alloc(src, (size_t)len);
}
uint8_t __iris_std_str_byte_at(uint64_t s, size_t idx) {
    if (s == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
    if (idx >= hdr->len) return 0;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    return (uint8_t)src[idx];
}
int32_t __iris_std_str_cmp(uint64_t s1, uint64_t s2) {
    if (s1 == s2) return 0;
    if (s1 == 0) return -1;
    if (s2 == 0) return 1;
    FlatStrHeader *h1 = (FlatStrHeader *)(uintptr_t)s1;
    FlatStrHeader *h2 = (FlatStrHeader *)(uintptr_t)s2;
    if (h1->hash != h2->hash && h1->len == h2->len) {
    }
    size_t min_len = (h1->len < h2->len) ? (size_t)h1->len : (size_t)h2->len;
    const char *b1 = (const char *)(uintptr_t)(s1 + sizeof(FlatStrHeader));
    const char *b2 = (const char *)(uintptr_t)(s2 + sizeof(FlatStrHeader));
    int cmp = memcmp(b1, b2, min_len);
    if (cmp != 0) return cmp;
    if (h1->len < h2->len) return -1;
    if (h1->len > h2->len) return 1;
    return 0;
}
size_t __iris_std_str_len(uint64_t s) {
    if (s == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
    return (size_t)hdr->len;
}
const char* __iris_std_str_bytes(uint64_t s) {
    if (s == 0) return "";
    return (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
}
static inline int is_iris_str(uint64_t val) {
    return (val >= (uint64_t)(uintptr_t)s_stack0 && val < (uint64_t)(uintptr_t)(s_stack0 + s_top0));
}
static inline size_t fast_i64_to_ascii(int64_t v, char *out) {
    char tmp[32];
    size_t n = 0;
    uint64_t uv;
    int neg = 0;
    if (v < 0) {
        neg = 1;
        uv = (uint64_t)(-(v + 1)) + 1ULL;
    } else {
        uv = (uint64_t)v;
        if (uv < 10) {
            out[0] = (char)('0' + uv);
            return 1;
        }
        if (uv < 100) {
            out[0] = (char)('0' + (uv / 10));
            out[1] = (char)('0' + (uv % 10));
            return 2;
        }
        if (uv < 1000) {
            uint64_t q = uv / 100;
            uint64_t r = uv - q * 100;
            out[0] = (char)('0' + q);
            out[1] = (char)('0' + (r / 10));
            out[2] = (char)('0' + (r % 10));
            return 3;
        }
    }
    if (uv == 0) {
        out[0] = '0';
        return 1;
    }
    while (uv > 0) {
        tmp[n++] = (char)('0' + (uv % 10));
        uv /= 10;
    }
    size_t pos = 0;
    if (neg) out[pos++] = '-';
    while (n > 0) {
        out[pos++] = tmp[--n];
    }
    return pos;
}
uint64_t __iris_std_str_concat_n(uint64_t count, uint64_t vals_addr, uint64_t kinds_mask) {
    if (count == 0) return __iris_std_str_alloc("", 0);
    if (count > 32) count = 32;
    const uint64_t *vals = (const uint64_t *)(uintptr_t)vals_addr;
    char tmp_buf[32][64];
    const char *ptrs[32];
    size_t lens[32];
    size_t total_len = 0;
    uint64_t i;
    for (i = 0; i < count; i++) {
        uint64_t k = (kinds_mask >> (i * 2)) & 3ULL;
        uint64_t v = vals[i];
        if (k == 0) {
            if (v != 0 && v != IRIS_NIL) {
                FlatStrHeader *h = (FlatStrHeader *)(uintptr_t)v;
                ptrs[i] = (const char *)(uintptr_t)(v + sizeof(FlatStrHeader));
                lens[i] = (size_t)h->len;
            } else {
                ptrs[i] = "";
                lens[i] = 0;
            }
        } else if (k == 1) {
            ptrs[i] = tmp_buf[i];
            lens[i] = fast_i64_to_ascii((int64_t)v, tmp_buf[i]);
        } else if (k == 2) {
            double d = to_double_val(v);
            int n = snprintf(tmp_buf[i], 64, "%.14g", d);
            ptrs[i] = tmp_buf[i];
            lens[i] = n > 0 ? (size_t)n : 0;
        } else {
            if (v == IRIS_NIL) {
                ptrs[i] = "nil";
                lens[i] = 3;
            } else if (is_iris_str(v)) {
                FlatStrHeader *h = (FlatStrHeader *)(uintptr_t)v;
                ptrs[i] = (const char *)(uintptr_t)(v + sizeof(FlatStrHeader));
                lens[i] = (size_t)h->len;
            } else if (is_float_bits(v)) {
                double d = to_double_val(v);
                int n = snprintf(tmp_buf[i], 64, "%.14g", d);
                ptrs[i] = tmp_buf[i];
                lens[i] = n > 0 ? (size_t)n : 0;
            } else {
                ptrs[i] = tmp_buf[i];
                lens[i] = fast_i64_to_ascii((int64_t)v, tmp_buf[i]);
            }
        }
        total_len += lens[i];
    }
    size_t total_bytes = sizeof(FlatStrHeader) + total_len + 1;
    uint64_t ptr = __iris_std_stack_alloc(0, total_bytes, 8);
    if (ptr == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)ptr;
    hdr->len = (uint64_t)total_len;
    char *dest = (char *)(uintptr_t)(ptr + sizeof(FlatStrHeader));
    size_t off = 0;
    for (i = 0; i < count; i++) {
        if (lens[i] > 0) {
            memcpy(dest + off, ptrs[i], lens[i]);
            off += lens[i];
        }
    }
    dest[total_len] = '\0';
    hdr->hash = 0;
    return ptr;
}
uint64_t __iris_std_val_eq(uint64_t a, uint64_t b) {
    if (a == b) return 1;
    if (a == IRIS_NIL || b == IRIS_NIL) return 0;
    if (is_iris_str(a) && is_iris_str(b)) {
        return __iris_std_str_cmp(a, b) == 0 ? 1 : 0;
    }
    if (is_iris_str(a) || is_iris_str(b)) {
        return 0;
    }
    if (is_float_bits(a) || is_float_bits(b)) {
        return (to_double_val(a) == to_double_val(b)) ? 1 : 0;
    }
    return ((int64_t)a == (int64_t)b) ? 1 : 0;
}
uint64_t __iris_std_val_lt(uint64_t a, uint64_t b) {
    if (is_iris_str(a) && is_iris_str(b)) {
        return __iris_std_str_cmp(a, b) < 0 ? 1 : 0;
    }
    if (is_float_bits(a) || is_float_bits(b)) {
        return (to_double_val(a) < to_double_val(b)) ? 1 : 0;
    }
    return ((int64_t)a < (int64_t)b) ? 1 : 0;
}
uint64_t __iris_std_val_le(uint64_t a, uint64_t b) {
    if (is_iris_str(a) && is_iris_str(b)) {
        return __iris_std_str_cmp(a, b) <= 0 ? 1 : 0;
    }
    if (is_float_bits(a) || is_float_bits(b)) {
        return (to_double_val(a) <= to_double_val(b)) ? 1 : 0;
    }
    return ((int64_t)a <= (int64_t)b) ? 1 : 0;
}
uint64_t __iris_std_val_len(uint64_t v) {
    if (v == 0) return 0;
    if (v >= (uint64_t)(uintptr_t)s_stack0 && v < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)v;
        return hdr->len;
    }
    if (v >= (uint64_t)(uintptr_t)s_stack1 && v < (uint64_t)(uintptr_t)(s_stack1 + s_top1)) {
        uint64_t len = 0;
        while (1) {
            uint64_t item = __iris_std_table_raw_get(v, len);
            if (item == IRIS_NIL) break;
            len++;
        }
        return len;
    }
    return 0;
}
void __iris_std_debug_call_check(uint64_t closure, uint64_t proto_id, uint64_t pc) {
    if (closure == 0) {
        fprintf(stderr, "[FATAL] attempt to call nil closure in proto=%llu pc=%llu\n", (unsigned long long)proto_id, (unsigned long long)pc);
        fflush(stderr);
    }
}
typedef struct MapSlot {
    uint64_t key;
    uint64_t val;
    uint64_t orig_key;
    uint8_t occupied;
    uint8_t _pad[7];
} MapSlot;
typedef struct FlatMapHeader {
    uint64_t capacity;
    uint64_t count;
} FlatMapHeader;
uint64_t __iris_std_map_alloc(size_t initial_cap) {
    if (initial_cap < 16) initial_cap = 16;
    size_t cap = 1;
    while (cap < initial_cap) cap <<= 1;
    size_t total_bytes = sizeof(FlatMapHeader) + (cap * sizeof(MapSlot));
    uint64_t ptr = __iris_std_stack_alloc(2, total_bytes, 8);
    if (ptr == 0) return 0;
    FlatMapHeader *hdr = (FlatMapHeader *)(uintptr_t)ptr;
    hdr->capacity = (uint64_t)cap;
    hdr->count = 0;
    memset((void *)(uintptr_t)(ptr + sizeof(FlatMapHeader)), 0, cap * sizeof(MapSlot));
    return ptr;
}
void __iris_std_map_set(uint64_t map_ptr, uint64_t key, uint64_t val) {
    if (map_ptr == 0) return;
    FlatMapHeader *hdr = (FlatMapHeader *)(uintptr_t)map_ptr;
    MapSlot *slots = (MapSlot *)(uintptr_t)(map_ptr + sizeof(FlatMapHeader));
    size_t mask = (size_t)(hdr->capacity - 1);
    size_t idx = (size_t)(key * 11400714819323198485ULL) & mask;
    size_t i;
    for (i = 0; i < hdr->capacity; i++) {
        size_t slot_idx = (idx + i) & mask;
        if (!slots[slot_idx].occupied) {
            slots[slot_idx].key = key;
            slots[slot_idx].val = val;
            slots[slot_idx].occupied = 1;
            hdr->count++;
            return;
        } else if (slots[slot_idx].key == key) {
            slots[slot_idx].val = val;
            return;
        }
    }
}
uint64_t __iris_std_map_get(uint64_t map_ptr, uint64_t key) {
    if (map_ptr == 0) return 0;
    FlatMapHeader *hdr = (FlatMapHeader *)(uintptr_t)map_ptr;
    MapSlot *slots = (MapSlot *)(uintptr_t)(map_ptr + sizeof(FlatMapHeader));
    size_t mask = (size_t)(hdr->capacity - 1);
    size_t idx = (size_t)(key * 11400714819323198485ULL) & mask;
    size_t i;
    for (i = 0; i < hdr->capacity; i++) {
        size_t slot_idx = (idx + i) & mask;
        if (!slots[slot_idx].occupied) {
            return 0;
        }
        if (slots[slot_idx].key == key) {
            return slots[slot_idx].val;
        }
    }
    return 0;
}
int32_t __iris_std_map_has(uint64_t map_ptr, uint64_t key) {
    if (map_ptr == 0) return 0;
    FlatMapHeader *hdr = (FlatMapHeader *)(uintptr_t)map_ptr;
    MapSlot *slots = (MapSlot *)(uintptr_t)(map_ptr + sizeof(FlatMapHeader));
    size_t mask = (size_t)(hdr->capacity - 1);
    size_t idx = (size_t)(key * 11400714819323198485ULL) & mask;
    size_t i;
    for (i = 0; i < hdr->capacity; i++) {
        size_t slot_idx = (idx + i) & mask;
        if (!slots[slot_idx].occupied) {
            return 0;
        }
        if (slots[slot_idx].key == key) {
            return 1;
        }
    }
    return 0;
}
typedef struct TableHeader {
    uint64_t metatable_ptr;
    uint64_t array_capacity;
    uint64_t array_length;
    uint64_t hash_capacity;
    uint64_t hash_count;
    uint64_t inline_array_cap;
    uint64_t ext_array_ptr;
} TableHeader;
static inline uint64_t *get_table_arr(TableHeader *hdr, uint64_t table_ptr) {
    return hdr->ext_array_ptr
        ? (uint64_t *)(uintptr_t)hdr->ext_array_ptr
        : (uint64_t *)(uintptr_t)(table_ptr + sizeof(TableHeader));
}
static inline MapSlot *get_table_slots(TableHeader *hdr, uint64_t table_ptr) {
    return (MapSlot *)(uintptr_t)(table_ptr + sizeof(TableHeader) + (hdr->inline_array_cap * sizeof(uint64_t)));
}
#define EXT_ARRAY_MAX_CAP (1ULL << 27)
static int grow_table_array(TableHeader *hdr, uint64_t table_ptr, uint64_t needed_idx) {
    uint64_t old_cap = hdr->array_capacity;
    uint64_t new_cap = (old_cap > 0) ? (old_cap * 2) : 128;
    while (new_cap <= needed_idx) {
        if (new_cap > EXT_ARRAY_MAX_CAP) return 0;
        new_cap *= 2;
    }
    if (new_cap > EXT_ARRAY_MAX_CAP) new_cap = EXT_ARRAY_MAX_CAP;
    if (needed_idx >= new_cap) return 0;
    uint64_t *new_arr;
    if (hdr->ext_array_ptr == 0 ||
        (hdr->ext_array_ptr >= (uint64_t)(uintptr_t)s_stack1 &&
         hdr->ext_array_ptr < (uint64_t)(uintptr_t)(s_stack1 + s_top1))) {
        void *mapped = mmap(NULL, (size_t)(EXT_ARRAY_MAX_CAP * sizeof(uint64_t)),
                            PROT_READ | PROT_WRITE,
                            MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
        if (mapped == MAP_FAILED) return 0;
        new_arr = (uint64_t *)mapped;
        if (old_cap > 0) {
            memcpy(new_arr, (const void *)get_table_arr(hdr, table_ptr), (size_t)old_cap * sizeof(uint64_t));
        }
        hdr->ext_array_ptr = (uint64_t)(uintptr_t)new_arr;
    } else {
        new_arr = (uint64_t *)(uintptr_t)hdr->ext_array_ptr;
    }
    for (uint64_t i = old_cap; i < new_cap; i++) {
        new_arr[i] = IRIS_NIL;
    }
    hdr->array_capacity = new_cap;
    return 1;
}
uint64_t __iris_std_table_alloc(size_t initial_array_cap, size_t initial_hash_cap) {
    if (initial_array_cap == 0 && initial_hash_cap == 0) {
        initial_hash_cap = 4;
    }
    size_t hash_cap = 0;
    if (initial_hash_cap > 0) {
        hash_cap = 1;
        while (hash_cap < initial_hash_cap) hash_cap <<= 1;
        if (hash_cap < 4) hash_cap = 4;
    }
    size_t array_bytes = initial_array_cap * sizeof(uint64_t);
    size_t hash_bytes = hash_cap * sizeof(MapSlot);
    size_t total_bytes = sizeof(TableHeader) + array_bytes + hash_bytes;
    uint64_t ptr = __iris_std_stack_alloc(1, total_bytes, 8);
    if (ptr == 0) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)ptr;
    hdr->metatable_ptr = 0;
    hdr->array_capacity = (uint64_t)initial_array_cap;
    hdr->array_length = 0;
    hdr->hash_capacity = (uint64_t)hash_cap;
    hdr->hash_count = 0;
    hdr->inline_array_cap = (uint64_t)initial_array_cap;
    hdr->ext_array_ptr = 0;
    if (array_bytes > 0) {
        uint64_t *arr_init = (uint64_t *)(uintptr_t)(ptr + sizeof(TableHeader));
        for (size_t ai = 0; ai < initial_array_cap; ai++) {
            arr_init[ai] = IRIS_NIL;
        }
    }
    if (hash_bytes > 0) {
        memset((void *)(uintptr_t)(ptr + sizeof(TableHeader) + array_bytes), 0, hash_bytes);
    }
    return ptr;
}
void __iris_std_table_set_metatable(uint64_t table_ptr, uint64_t mt_ptr) {
    if (table_ptr == 0) return;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    hdr->metatable_ptr = mt_ptr;
}
uint64_t __iris_std_table_get_metatable(uint64_t table_ptr) {
    if (table_ptr == 0) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    return hdr->metatable_ptr;
}
static int raw_lookup_hash(TableHeader *hdr, uint64_t table_ptr, uint64_t key, uint64_t *out_val) {
    if (hdr->hash_capacity == 0) return 0;
    MapSlot *slots = get_table_slots(hdr, table_ptr);
    size_t mask = (size_t)(hdr->hash_capacity - 1);
    size_t idx = (size_t)(key * 11400714819323198485ULL) & mask;
    size_t i;
    for (i = 0; i < hdr->hash_capacity; i++) {
        size_t sidx = (idx + i) & mask;
        if (!slots[sidx].occupied) {
            return 0;
        }
        if (slots[sidx].key == key) {
            if (out_val) *out_val = slots[sidx].val;
            return 1;
        }
    }
    return 0;
}
uint64_t __iris_std_table_raw_get(uint64_t table_ptr, uint64_t key) {
    if (table_ptr == 0) return IRIS_NIL;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (key < hdr->array_capacity) {
        uint64_t *arr = get_table_arr(hdr, table_ptr);
        return arr[key];
    }
    uint64_t val = 0;
    if (raw_lookup_hash(hdr, table_ptr, key, &val)) {
        return val;
    }
    return IRIS_NIL;
}
static void table_raw_set_orig(uint64_t table_ptr, uint64_t key, uint64_t orig_key, uint64_t val) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (key < hdr->array_capacity) {
        uint64_t *arr = get_table_arr(hdr, table_ptr);
        arr[key] = val;
        if (val != IRIS_NIL && key >= hdr->array_length) {
            hdr->array_length = key + 1;
        }
        return;
    }
    if (orig_key == 0 && key < 100000000ULL && key <= hdr->array_length + 1024) {
        if (grow_table_array(hdr, table_ptr, key)) {
            uint64_t *arr = get_table_arr(hdr, table_ptr);
            arr[key] = val;
            if (val != IRIS_NIL && key >= hdr->array_length) {
                hdr->array_length = key + 1;
            }
            return;
        }
    }
    if (hdr->hash_capacity == 0) return;
    MapSlot *slots = get_table_slots(hdr, table_ptr);
    size_t mask = (size_t)(hdr->hash_capacity - 1);
    size_t idx = (size_t)(key * 11400714819323198485ULL) & mask;
    size_t i;
    int64_t first_deleted = -1;
    for (i = 0; i < hdr->hash_capacity; i++) {
        size_t sidx = (idx + i) & mask;
        if (!slots[sidx].occupied) {
            size_t dst = (first_deleted >= 0) ? (size_t)first_deleted : sidx;
            slots[dst].key = key;
            slots[dst].orig_key = orig_key;
            slots[dst].val = val;
            if (!slots[dst].occupied) {
                slots[dst].occupied = 1;
                hdr->hash_count++;
            }
            return;
        } else if (slots[sidx].key == key) {
            if (orig_key != 0) slots[sidx].orig_key = orig_key;
            slots[sidx].val = val;
            return;
        } else if (slots[sidx].val == IRIS_NIL && first_deleted < 0) {
            first_deleted = (int64_t)sidx;
        }
    }
    if (first_deleted >= 0) {
        size_t dst = (size_t)first_deleted;
        slots[dst].key = key;
        slots[dst].orig_key = orig_key;
        slots[dst].val = val;
    }
}
void __iris_std_table_raw_set(uint64_t table_ptr, uint64_t key, uint64_t val) {
    table_raw_set_orig(table_ptr, key, 0, val);
}
int32_t __iris_std_table_has(uint64_t table_ptr, uint64_t key) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (key < hdr->array_capacity) {
        uint64_t *arr = get_table_arr(hdr, table_ptr);
        return arr[key] != IRIS_NIL;
    }
    uint64_t val = IRIS_NIL;
    if (!raw_lookup_hash(hdr, table_ptr, key, &val)) return 0;
    return val != IRIS_NIL;
}
#define MM_INDEX    0x1001ULL
#define MM_INDEX_HASH 187ULL
#define MM_NEWINDEX 0x1002ULL
#define MM_NEWINDEX_HASH 133ULL
#define MM_ADD      0x1003ULL
#define MM_SUB      0x1004ULL
#define MM_MUL      0x1005ULL
#define MM_DIV      0x1006ULL
#define MM_CONCAT   0x1007ULL
#define MM_EQ       0x1008ULL
#define MM_LT       0x1009ULL
#define MM_LE       0x100AULL
static uint64_t s_str_match_closure[2]   = { 10001, 0 };
static uint64_t s_str_sub_closure[2]     = { 10002, 0 };
static uint64_t s_str_format_closure[2]  = { 10003, 0 };
static uint64_t s_str_upper_closure[2]   = { 10004, 0 };
static uint64_t s_str_lower_closure[2]   = { 10005, 0 };
static uint64_t s_str_find_closure[2]    = { 10006, 0 };
static uint64_t s_str_len_closure[2]     = { 10007, 0 };
static uint64_t s_str_byte_closure[2]    = { 10008, 0 };
static uint64_t s_str_rep_closure[2]     = { 10009, 0 };
static uint64_t s_str_reverse_closure[2] = { 10010, 0 };
static uint64_t s_str_gmatch_closure[2]  = { 10011, 0 };
static uint64_t s_str_gsub_closure[2]    = { 10012, 0 };
static uint64_t s_str_char_closure[2]    = { 10013, 0 };
static uint64_t hash_str_slot_c(const char *s, size_t len) {
    if (len == 7 && memcmp(s, "__index", 7) == 0) return 0x1001ULL;
    if (len == 10 && memcmp(s, "__newindex", 10) == 0) return 0x1002ULL;
    if (len == 5 && memcmp(s, "__add", 5) == 0) return 0x1003ULL;
    if (len == 5 && memcmp(s, "__sub", 5) == 0) return 0x1004ULL;
    if (len == 5 && memcmp(s, "__mul", 5) == 0) return 0x1005ULL;
    if (len == 5 && memcmp(s, "__div", 5) == 0) return 0x1006ULL;
    if (len == 8 && memcmp(s, "__concat", 8) == 0) return 0x1007ULL;
    if (len == 4 && memcmp(s, "__eq", 4) == 0) return 0x1008ULL;
    if (len == 4 && memcmp(s, "__lt", 4) == 0) return 0x1009ULL;
    if (len == 4 && memcmp(s, "__le", 4) == 0) return 0x100AULL;
    uint64_t h = 5381;
    for (size_t i = 0; i < len; i++) {
        h = ((h << 5) + h) + (uint8_t)s[i];
    }
    return 1024ULL + (h & 0xFFFFFFFFULL);
}
static uint64_t get_str_method_closure(uint64_t slot) {
    switch (slot) {
        case 267034226ULL:  return (uint64_t)(uintptr_t)s_str_match_closure;
        case 193507215ULL:  return (uint64_t)(uintptr_t)s_str_sub_closure;
        case 4259723438ULL: return (uint64_t)(uintptr_t)s_str_format_closure;
        case 277056369ULL:  return (uint64_t)(uintptr_t)s_str_upper_closure;
        case 266354766ULL:  return (uint64_t)(uintptr_t)s_str_lower_closure;
        case 2090258278ULL: return (uint64_t)(uintptr_t)s_str_find_closure;
        case 193499076ULL:  return (uint64_t)(uintptr_t)s_str_len_closure;
        case 2090132153ULL: return (uint64_t)(uintptr_t)s_str_byte_closure;
        case 193505612ULL:  return (uint64_t)(uintptr_t)s_str_rep_closure;
        case 1062754497ULL: return (uint64_t)(uintptr_t)s_str_reverse_closure;
        case 916441ULL:     return (uint64_t)(uintptr_t)s_str_gmatch_closure;
        case 2090305334ULL: return (uint64_t)(uintptr_t)s_str_gsub_closure;
        case 2090148963ULL: return (uint64_t)(uintptr_t)s_str_char_closure;
        default:  return 0;
    }
}
uint64_t __iris_std_table_get(uint64_t table_ptr, uint64_t key) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return IRIS_NIL;
    if (table_ptr >= (uint64_t)(uintptr_t)s_stack0 && table_ptr < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        if (key >= (uint64_t)(uintptr_t)s_stack0 && key < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
            FlatStrHeader *kh = (FlatStrHeader *)(uintptr_t)key;
            const char *ks = (const char *)(uintptr_t)(key + sizeof(FlatStrHeader));
            key = hash_str_slot_c(ks, kh->len);
        }
        return get_str_method_closure(key);
    }
    uint64_t val = __iris_std_table_raw_get(table_ptr, key);
    if (val != IRIS_NIL) return val;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    uint64_t mt = hdr->metatable_ptr;
    int depth = 0;
    while (mt != 0 && mt != IRIS_NIL && depth < 10) {
        uint64_t index_handler = __iris_std_table_raw_get(mt, MM_INDEX);
        if (index_handler == 0 || index_handler == IRIS_NIL) {
            index_handler = __iris_std_table_raw_get(mt, MM_INDEX_HASH);
        }
        if (index_handler == 0 || index_handler == IRIS_NIL) break;
        uint64_t fallback_val = __iris_std_table_raw_get(index_handler, key);
        if (fallback_val != IRIS_NIL) {
            return fallback_val;
        }
        TableHeader *fhdr = (TableHeader *)(uintptr_t)index_handler;
        mt = fhdr->metatable_ptr;
        depth++;
    }
    return IRIS_NIL;
}
static __attribute__((noinline)) uint64_t table_get_any_slow(uint64_t table_ptr, uint64_t key) {
    if (key >= 1 && key < 100000000ULL) {
        return __iris_std_table_get(table_ptr, key - 1);
    }
    if (key == 0) {
        return __iris_std_table_get(table_ptr, 0x9e3779b97f4a7c15ULL);
    }
    if (table_ptr >= (uint64_t)(uintptr_t)s_stack0 && table_ptr < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        return __iris_std_table_get(table_ptr, key);
    }
    if (key >= (uint64_t)(uintptr_t)s_stack0 && key < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *kh = (FlatStrHeader *)(uintptr_t)key;
        const char *ks = (const char *)(uintptr_t)(key + sizeof(FlatStrHeader));
        uint64_t slot = hash_str_slot_c(ks, kh->len);
        return __iris_std_table_get(table_ptr, slot);
    }
    return __iris_std_table_get(table_ptr, key);
}
uint64_t __iris_std_table_get_any(uint64_t table_ptr, uint64_t key) {
    if (__builtin_expect(table_ptr == 0 || table_ptr == IRIS_NIL, 0)) return IRIS_NIL;
    if (__builtin_expect(key >= 1 && key < 100000000ULL, 1)) {
        TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
        uint64_t idx = key - 1;
        if (__builtin_expect(idx < hdr->array_capacity, 1)) {
            uint64_t val = get_table_arr(hdr, table_ptr)[idx];
            if (__builtin_expect(val != IRIS_NIL || hdr->metatable_ptr == 0 || hdr->metatable_ptr == IRIS_NIL, 1)) {
                return val;
            }
        }
    }
    return table_get_any_slow(table_ptr, key);
}
static __attribute__((noinline)) void table_set_any_slow(uint64_t table_ptr, uint64_t key, uint64_t val) {
    if (key >= 1 && key < 100000000ULL) {
        TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
        uint64_t idx = key - 1;
        if (idx <= hdr->array_length + 1024 && (hdr->metatable_ptr == 0 || hdr->metatable_ptr == IRIS_NIL)) {
            if (grow_table_array(hdr, table_ptr, idx)) {
                uint64_t *arr = get_table_arr(hdr, table_ptr);
                arr[idx] = val;
                if (val != IRIS_NIL && idx >= hdr->array_length) {
                    hdr->array_length = idx + 1;
                }
                return;
            }
        }
        __iris_std_table_set(table_ptr, idx, val);
        return;
    }
    if (key >= (uint64_t)(uintptr_t)s_stack0 && key < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *kh = (FlatStrHeader *)(uintptr_t)key;
        const char *ks = (const char *)(uintptr_t)(key + sizeof(FlatStrHeader));
        uint64_t slot = hash_str_slot_c(ks, kh->len);
        __iris_std_table_set(table_ptr, slot, val);
        table_raw_set_orig(table_ptr, slot, key, val);
        return;
    }
    if (key == 0) {
        __iris_std_table_set(table_ptr, 0x9e3779b97f4a7c15ULL, val);
        return;
    }
    __iris_std_table_set(table_ptr, key, val);
}
void __iris_std_table_set_any(uint64_t table_ptr, uint64_t key, uint64_t val) {
    if (__builtin_expect(table_ptr == 0 || table_ptr == IRIS_NIL, 0)) return;
    if (__builtin_expect(key >= 1 && key < 100000000ULL, 1)) {
        TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
        uint64_t idx = key - 1;
        if (__builtin_expect(idx < hdr->array_capacity, 1)) {
            uint64_t *arr = get_table_arr(hdr, table_ptr);
            if (__builtin_expect(hdr->metatable_ptr == 0 || hdr->metatable_ptr == IRIS_NIL || arr[idx] != IRIS_NIL, 1)) {
                arr[idx] = val;
                if (val != IRIS_NIL && idx >= hdr->array_length) {
                    hdr->array_length = idx + 1;
                }
                return;
            }
        }
    }
    table_set_any_slow(table_ptr, key, val);
}
uint64_t __iris_std_table_ensure_arr(uint64_t table_ptr, uint64_t min_cap) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (hdr->metatable_ptr != 0 && hdr->metatable_ptr != IRIS_NIL) return 0;
    if (min_cap == 0 || min_cap >= 100000000ULL) return 0;
    if (hdr->array_capacity < min_cap) {
        if (!grow_table_array(hdr, table_ptr, min_cap - 1)) return 0;
    }
    return (uint64_t)(uintptr_t)get_table_arr(hdr, table_ptr);
}
uint64_t __iris_std_table_ensure_arr_w(uint64_t table_ptr, uint64_t min_cap) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (hdr->metatable_ptr != 0 && hdr->metatable_ptr != IRIS_NIL) return 0;
    if (min_cap == 0 || min_cap >= EXT_ARRAY_MAX_CAP) return 0;
    if (hdr->array_capacity < min_cap) {
        uint64_t old_cap = hdr->array_capacity;
        if (hdr->ext_array_ptr == 0 && min_cap <= 65536ULL) {
            uint64_t arr_ptr = __iris_std_stack_alloc(1, (size_t)min_cap * sizeof(uint64_t), 8);
            if (arr_ptr == 0) return 0;
            if (old_cap > 0) {
                memcpy((void *)(uintptr_t)arr_ptr, (const void *)(uintptr_t)(table_ptr + sizeof(TableHeader)), (size_t)old_cap * sizeof(uint64_t));
            }
            hdr->ext_array_ptr = arr_ptr;
            hdr->array_capacity = min_cap;
            return arr_ptr;
        }
        if (hdr->ext_array_ptr == 0 ||
            (hdr->ext_array_ptr >= (uint64_t)(uintptr_t)s_stack1 &&
             hdr->ext_array_ptr < (uint64_t)(uintptr_t)(s_stack1 + s_top1))) {
            void *mapped = mmap(NULL, (size_t)(EXT_ARRAY_MAX_CAP * sizeof(uint64_t)),
                                PROT_READ | PROT_WRITE,
                                MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
            if (mapped == MAP_FAILED) return 0;
            uint64_t *new_arr = (uint64_t *)mapped;
            if (old_cap > 0) {
                memcpy(new_arr, (const void *)get_table_arr(hdr, table_ptr), (size_t)old_cap * sizeof(uint64_t));
            }
            hdr->ext_array_ptr = (uint64_t)(uintptr_t)new_arr;
        }
        hdr->array_capacity = min_cap;
    }
    return (uint64_t)(uintptr_t)get_table_arr(hdr, table_ptr);
}
void __iris_std_table_set_arr_len(uint64_t table_ptr, uint64_t new_len) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (new_len > hdr->array_length && new_len <= hdr->array_capacity) {
        hdr->array_length = new_len;
    }
}
void __iris_std_table_set(uint64_t table_ptr, uint64_t key, uint64_t val) {
    if (table_ptr == 0 || table_ptr == IRIS_NIL) return;
    if (__iris_std_table_has(table_ptr, key)) {
        __iris_std_table_raw_set(table_ptr, key, val);
        return;
    }
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    if (hdr->metatable_ptr != 0 && hdr->metatable_ptr != IRIS_NIL) {
        uint64_t newindex_handler = __iris_std_table_raw_get(hdr->metatable_ptr, MM_NEWINDEX);
        if (newindex_handler == 0 || newindex_handler == IRIS_NIL) {
            newindex_handler = __iris_std_table_raw_get(hdr->metatable_ptr, MM_NEWINDEX_HASH);
        }
        if (newindex_handler != 0 && newindex_handler != IRIS_NIL) {
            __iris_std_table_raw_set(newindex_handler, key, val);
            return;
        }
    }
    __iris_std_table_raw_set(table_ptr, key, val);
}
static int is_valid_s1_table_ptr(uint64_t ptr) {
    if (ptr == 0) return 0;
    uint8_t *p = (uint8_t *)(uintptr_t)ptr;
    if (p >= s_stack1 && p + sizeof(TableHeader) <= s_stack1 + s_top1) {
        return 1;
    }
    return 0;
}
uint64_t __iris_std_table_dispatch_mmbin(uint32_t op_tag, uint64_t op1, uint64_t op2) {
    uint64_t mm_handler = 0;
    if (is_valid_s1_table_ptr(op1)) {
        TableHeader *hdr1 = (TableHeader *)(uintptr_t)op1;
        if (is_valid_s1_table_ptr(hdr1->metatable_ptr)) {
            mm_handler = __iris_std_table_raw_get(hdr1->metatable_ptr, (uint64_t)op_tag);
        }
    }
    if ((mm_handler == 0 || mm_handler == IRIS_NIL) && is_valid_s1_table_ptr(op2)) {
        TableHeader *hdr2 = (TableHeader *)(uintptr_t)op2;
        if (is_valid_s1_table_ptr(hdr2->metatable_ptr)) {
            mm_handler = __iris_std_table_raw_get(hdr2->metatable_ptr, (uint64_t)op_tag);
        }
    }
    return (mm_handler == IRIS_NIL) ? 0 : mm_handler;
}
int32_t __iris_std_table_inext(uint64_t table_ptr, uint64_t *inout_index, uint64_t *out_val) {
    if (table_ptr == 0 || inout_index == NULL || out_val == NULL) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    uint64_t next_idx = *inout_index + 1;
    if (next_idx < hdr->array_capacity) {
        uint64_t *arr = get_table_arr(hdr, table_ptr);
        if (arr[next_idx] != IRIS_NIL) {
            *inout_index = next_idx;
            *out_val = arr[next_idx];
            return 1;
        }
    }
    return 0;
}
int32_t __iris_std_table_next(uint64_t table_ptr, uint64_t *inout_key, uint64_t *out_val) {
    if (table_ptr == 0 || inout_key == NULL || out_val == NULL) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)table_ptr;
    uint64_t cur_key = *inout_key;
    uint64_t *arr = get_table_arr(hdr, table_ptr);
    size_t start_arr = (cur_key == UINT64_MAX) ? 0 : (size_t)(cur_key + 1);
    size_t i;
    for (i = start_arr; i < hdr->array_capacity; i++) {
        if (arr[i] != IRIS_NIL) {
            *inout_key = (uint64_t)i;
            *out_val = arr[i];
            return 1;
        }
    }
    if (hdr->hash_capacity > 0) {
        MapSlot *slots = get_table_slots(hdr, table_ptr);
        int found_prev = (cur_key == UINT64_MAX || cur_key < hdr->array_capacity) ? 1 : 0;
        for (i = 0; i < hdr->hash_capacity; i++) {
            if (slots[i].occupied) {
                if (!found_prev) {
                    if (slots[i].key == cur_key || (slots[i].orig_key != 0 && slots[i].orig_key == cur_key)) {
                        found_prev = 1;
                    }
                    continue;
                }
                if (slots[i].val == IRIS_NIL) continue;
                *inout_key = (slots[i].orig_key != 0) ? slots[i].orig_key : slots[i].key;
                *out_val = slots[i].val;
                return 1;
            }
        }
    }
    return 0;
}
typedef struct VarargPackHeader {
    uint64_t count;
    uint64_t args[];
} VarargPackHeader;
uint64_t __iris_std_vararg_pack(const uint64_t *args, size_t count) {
    size_t total_bytes = sizeof(VarargPackHeader) + (count * sizeof(uint64_t));
    uint64_t ptr = __iris_std_stack_alloc(0, total_bytes, 8);
    if (ptr == 0) return 0;
    VarargPackHeader *hdr = (VarargPackHeader *)(uintptr_t)ptr;
    hdr->count = (uint64_t)count;
    if (count > 0 && args != NULL) {
        memcpy(hdr->args, args, count * sizeof(uint64_t));
    }
    return ptr;
}
size_t __iris_std_vararg_unpack(uint64_t pack_ptr, uint64_t *out_args, size_t max_count) {
    if (pack_ptr == 0 || out_args == NULL || max_count == 0) return 0;
    VarargPackHeader *hdr = (VarargPackHeader *)(uintptr_t)pack_ptr;
    size_t to_copy = (size_t)hdr->count < max_count ? (size_t)hdr->count : max_count;
    if (to_copy > 0) {
        memcpy(out_args, hdr->args, to_copy * sizeof(uint64_t));
    }
    return to_copy;
}
int64_t __iris_std_str_find(uint64_t s, uint64_t pattern, int64_t init) {
    if (s == 0 || pattern == 0) return -1;
    size_t s_len = __iris_std_str_len(s);
    size_t p_len = __iris_std_str_len(pattern);
    if (p_len == 0) return 0;
    if (init < 0) init = (int64_t)s_len + init;
    if (init < 0) init = 0;
    if ((size_t)init >= s_len || p_len > s_len - (size_t)init) return -1;
    const char *s_bytes = __iris_std_str_bytes(s);
    const char *p_bytes = __iris_std_str_bytes(pattern);
    const char *found = (const char *)memmem(s_bytes + init, s_len - (size_t)init, p_bytes, p_len);
    if (!found) return -1;
    return (int64_t)(found - s_bytes);
}
uint64_t __iris_std_str_rep(uint64_t s, size_t n, uint64_t sep) {
    if (s == 0 || n == 0) return __iris_std_str_alloc("", 0);
    size_t s_len = __iris_std_str_len(s);
    size_t sep_len = (sep != 0) ? __iris_std_str_len(sep) : 0;
    size_t total_len = (s_len * n) + (sep_len * (n - 1));
    const char *s_bytes = __iris_std_str_bytes(s);
    const char *sep_bytes = (sep != 0) ? __iris_std_str_bytes(sep) : NULL;
    uint64_t out_str = __iris_std_str_alloc(NULL, total_len);
    if (out_str == 0) return 0;
    char *dest = (char *)(uintptr_t)__iris_std_str_bytes(out_str);
    size_t offset = 0;
    size_t i;
    for (i = 0; i < n; i++) {
        if (i > 0 && sep_len > 0) {
            memcpy(dest + offset, sep_bytes, sep_len);
            offset += sep_len;
        }
        memcpy(dest + offset, s_bytes, s_len);
        offset += s_len;
    }
    return out_str;
}
uint64_t __iris_std_str_reverse(uint64_t s) {
    if (s == 0) return 0;
    size_t len = __iris_std_str_len(s);
    if (len == 0) return s;
    const char *s_bytes = __iris_std_str_bytes(s);
    uint64_t out_str = __iris_std_str_alloc(NULL, len);
    if (out_str == 0) return 0;
    char *dest = (char *)(uintptr_t)__iris_std_str_bytes(out_str);
    size_t i;
    for (i = 0; i < len; i++) {
        dest[i] = s_bytes[len - 1 - i];
    }
    return out_str;
}
void __iris_std_io_print_str(uint64_t s, size_t len) {
    if (s == 0 || len == 0) return;
    const char *ptr = (const char *)(uintptr_t)s;
    ssize_t written = write(STDOUT_FILENO, ptr, len);
    (void)written;
}
void __iris_std_io_print_iris_str(uint64_t s, uint64_t suffix) {
    if (s != 0 && s != IRIS_NIL && s >= (uint64_t)(uintptr_t)s_stack0 && s < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
        const char *ptr = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
        if (hdr->len > 0) {
            fwrite(ptr, 1, (size_t)hdr->len, stdout);
        }
    }
    if (suffix == 1) {
        fwrite("\t", 1, 1, stdout);
    } else if (suffix == 2) {
        fwrite("\n", 1, 1, stdout);
    }
}
void __iris_std_io_println_iris_str(uint64_t s) {
    if (s == 0) {
        fwrite("\n", 1, 1, stdout);
        return;
    }
    if (s >= (uint64_t)(uintptr_t)s_stack0 && s < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
        const char *ptr = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
        if (hdr->len > 0) {
            fwrite(ptr, 1, (size_t)hdr->len, stdout);
        }
    }
    fwrite("\n", 1, 1, stdout);
}
uint64_t __iris_std_str_from_int(int64_t val) {
    char buf[32];
    int len = snprintf(buf, sizeof(buf), "%lld", (long long)val);
    return __iris_std_str_alloc(buf, len > 0 ? (size_t)len : 0);
}
uint64_t __iris_std_str_from_dec(double val) {
    char buf[64];
    int len = snprintf(buf, sizeof(buf), "%.14g", val);
    double check;
    if (sscanf(buf, "%lf", &check) == 1 && check != val) {
        len = snprintf(buf, sizeof(buf), "%.17g", val);
    }
    if (buf[strspn(buf, "-0123456789")] == '\0') {
        buf[len++] = '.';
        buf[len++] = '0';
        buf[len] = '\0';
    }
    return __iris_std_str_alloc(buf, len > 0 ? (size_t)len : 0);
}
uint64_t __iris_std_str_from_any(uint64_t val) {
    if (val == IRIS_NIL) {
        return __iris_std_str_alloc("nil", 3);
    }
    if (val >= (uint64_t)(uintptr_t)s_stack0 && val < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        return val;
    }
    uint64_t exp = (val >> 52) & 0x7FF;
    if (exp > 0 && exp < 0x7FF) {
        double d;
        memcpy(&d, &val, sizeof(double));
        return __iris_std_str_from_dec(d);
    }
    return __iris_std_str_from_int((int64_t)val);
}
void __iris_std_io_println_int(int64_t n) {
    char buf[32];
    int len = 0;
    int is_neg = 0;
    if (n < 0) {
        is_neg = 1;
        n = -n;
    }
    char tmp[32];
    int tpos = 0;
    if (n == 0) {
        tmp[tpos++] = '0';
    } else {
        while (n > 0) {
            tmp[tpos++] = (char)('0' + (n % 10));
            n /= 10;
        }
    }
    if (is_neg) {
        buf[len++] = '-';
    }
    while (tpos > 0) {
        buf[len++] = tmp[--tpos];
    }
    buf[len++] = '\n';
    ssize_t written = write(STDOUT_FILENO, buf, (size_t)len);
    (void)written;
}
void __iris_std_io_println_dec(double d) {
    char buf[64];
    int len = snprintf(buf, sizeof(buf), "%.14g", d);
    double check;
    if (sscanf(buf, "%lf", &check) == 1 && check != d) {
        len = snprintf(buf, sizeof(buf), "%.17g", d);
    }
    if (buf[strspn(buf, "-0123456789")] == '\0') {
        buf[len++] = '.';
        buf[len++] = '0';
    }
    buf[len++] = '\n';
    buf[len] = '\0';
    fwrite(buf, 1, (size_t)len, stdout);
}
uint64_t __iris_std_math_tointeger(uint64_t v) {
    if (v == IRIS_NIL || v == 0) return IRIS_NIL;
    if (is_iris_str(v)) {
        const char *s = __iris_std_str_bytes(v);
        char *endp = NULL;
        long long iv = strtoll(s, &endp, 10);
        if (endp == s || *endp != '\0') return IRIS_NIL;
        return (uint64_t)(int64_t)iv;
    }
    if (is_float_bits(v)) {
        double d = to_double_val(v);
        int64_t iv = (int64_t)d;
        return ((double)iv == d) ? (uint64_t)iv : IRIS_NIL;
    }
    return v;
}
uint64_t __iris_std_math_ult(uint64_t m, uint64_t n) {
    return (m < n) ? 1 : 0;
}
uint64_t __iris_std_math_type(uint64_t v) {
    if (v == IRIS_NIL || is_iris_str(v)) return IRIS_NIL;
    if (is_float_bits(v)) return __iris_std_str_alloc("float", 5);
    return __iris_std_str_alloc("integer", 7);
}
uint64_t __iris_std_os_setlocale(uint64_t locale_str, uint64_t cat_str) {
    int cat = LC_ALL;
    if (cat_str != 0 && cat_str != IRIS_NIL && is_iris_str(cat_str)) {
        const char *cs = __iris_std_str_bytes(cat_str);
        if (strcmp(cs, "collate") == 0) cat = LC_COLLATE;
        else if (strcmp(cs, "ctype") == 0) cat = LC_CTYPE;
        else if (strcmp(cs, "monetary") == 0) cat = LC_MONETARY;
        else if (strcmp(cs, "numeric") == 0) cat = LC_NUMERIC;
        else if (strcmp(cs, "time") == 0) cat = LC_TIME;
        else if (strcmp(cs, "all") == 0) cat = LC_ALL;
    }
    const char *loc = NULL;
    if (locale_str != 0 && locale_str != IRIS_NIL && is_iris_str(locale_str)) {
        loc = __iris_std_str_bytes(locale_str);
    }
    const char *res = setlocale(cat, loc);
    if (!res) return IRIS_NIL;
    return __iris_std_str_alloc(res, strlen(res));
}
uint64_t __iris_std_io_type(uint64_t obj) {
    if (obj == 0 || obj == IRIS_NIL || is_iris_str(obj) || is_float_bits(obj)) {
        return IRIS_NIL;
    }
    if (obj > 0x10000ULL) {
        return __iris_std_str_alloc("file", 4);
    }
    return IRIS_NIL;
}
double __iris_std_math_modf_int(double x) {
    double ip = 0.0;
    modf(x, &ip);
    return ip;
}
double __iris_std_math_modf_frac(double x) {
    double ip = 0.0;
    return modf(x, &ip);
}
uint64_t __iris_std_table_move(uint64_t a1, int64_t f, int64_t e, int64_t t, uint64_t a2) {
    if (a2 == 0 || a2 == IRIS_NIL) a2 = a1;
    if (a1 == 0 || a1 == IRIS_NIL || e < f) return a2;
    if (a2 == a1 && t > f && t <= e) {
        for (int64_t i = e; i >= f; i--) {
            uint64_t v = __iris_std_table_raw_get(a1, (uint64_t)(i - 1));
            __iris_std_table_raw_set(a2, (uint64_t)(t + (i - f) - 1), v);
        }
    } else {
        for (int64_t i = f; i <= e; i++) {
            uint64_t v = __iris_std_table_raw_get(a1, (uint64_t)(i - 1));
            __iris_std_table_raw_set(a2, (uint64_t)(t + (i - f) - 1), v);
        }
    }
    return a2;
}
static size_t iris_pack_get_num(const char **p, size_t def) {
    if (!isdigit((unsigned char)**p)) return def;
    size_t v = 0;
    while (isdigit((unsigned char)**p)) {
        v = v * 10 + (size_t)(**p - '0');
        (*p)++;
    }
    return v;
}
int64_t __iris_std_str_packsize(uint64_t fmt_h) {
    if (!is_iris_str(fmt_h)) return 0;
    const char *p = __iris_std_str_bytes(fmt_h);
    size_t total = 0;
    while (*p) {
        char c = *p++;
        switch (c) {
            case ' ': case '\t': case '<': case '>': case '=': break;
            case '!': (void)iris_pack_get_num(&p, 8); break;
            case 'b': case 'B': case 'x': total += 1; break;
            case 'h': case 'H': total += 2; break;
            case 'l': case 'L': case 'j': case 'J': case 'T': case 'n': case 'd': total += 8; break;
            case 'f': total += 4; break;
            case 'i': case 'I': total += iris_pack_get_num(&p, 4); break;
            case 'c': total += iris_pack_get_num(&p, 0); break;
            default: break;
        }
    }
    return (int64_t)total;
}
uint64_t __iris_std_str_pack(uint64_t fmt_h, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4) {
    if (!is_iris_str(fmt_h)) return __iris_std_str_alloc("", 0);
    const char *p = __iris_std_str_bytes(fmt_h);
    uint64_t args[4] = { a1, a2, a3, a4 };
    int ai = 0;
    int big_endian = 0;
    unsigned char buf[1024];
    size_t pos = 0;
    while (*p && pos < sizeof(buf) - 16) {
        char c = *p++;
        if (c == ' ' || c == '\t' || c == '=') continue;
        if (c == '<') { big_endian = 0; continue; }
        if (c == '>') { big_endian = 1; continue; }
        if (c == '!') { (void)iris_pack_get_num(&p, 8); continue; }
        if (c == 'x') { buf[pos++] = 0; continue; }
        uint64_t v = (ai < 4) ? args[ai++] : 0;
        if (c == 'b' || c == 'B') {
            buf[pos++] = (unsigned char)(v & 0xFF);
        } else if (c == 'h' || c == 'H' || c == 'i' || c == 'I' || c == 'l' || c == 'L' || c == 'j' || c == 'J' || c == 'T') {
            size_t sz = (c == 'h' || c == 'H') ? 2 :
                        (c == 'i' || c == 'I') ? iris_pack_get_num(&p, 4) : 8;
            if (sz > 8) sz = 8;
            for (size_t k = 0; k < sz; k++) {
                size_t shift = big_endian ? ((sz - 1 - k) * 8) : (k * 8);
                buf[pos++] = (unsigned char)((v >> shift) & 0xFF);
            }
        } else if (c == 'f') {
            float fv = (float)to_double_val(v);
            unsigned char fb[4];
            memcpy(fb, &fv, 4);
            for (int k = 0; k < 4; k++) buf[pos++] = big_endian ? fb[3 - k] : fb[k];
        } else if (c == 'd' || c == 'n') {
            double dv = to_double_val(v);
            unsigned char db[8];
            memcpy(db, &dv, 8);
            for (int k = 0; k < 8; k++) buf[pos++] = big_endian ? db[7 - k] : db[k];
        } else if (c == 'c') {
            size_t sz = iris_pack_get_num(&p, 0);
            const char *sb = is_iris_str(v) ? __iris_std_str_bytes(v) : "";
            size_t sl = strlen(sb);
            for (size_t k = 0; k < sz && pos < sizeof(buf); k++) {
                buf[pos++] = (k < sl) ? (unsigned char)sb[k] : 0;
            }
        } else if (c == 'z') {
            const char *sb = is_iris_str(v) ? __iris_std_str_bytes(v) : "";
            size_t sl = strlen(sb);
            for (size_t k = 0; k < sl && pos < sizeof(buf) - 1; k++) buf[pos++] = (unsigned char)sb[k];
            buf[pos++] = 0;
        }
    }
    return __iris_std_str_alloc((const char *)buf, pos);
}
uint64_t __iris_std_str_unpack(uint64_t fmt_h, uint64_t s_h, int64_t pos_1based) {
    if (!is_iris_str(fmt_h) || !is_iris_str(s_h)) return IRIS_NIL;
    const char *p = __iris_std_str_bytes(fmt_h);
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s_h;
    const unsigned char *data = (const unsigned char *)(uintptr_t)(s_h + sizeof(FlatStrHeader));
    size_t len = hdr->len;
    size_t pos = (pos_1based > 1) ? (size_t)(pos_1based - 1) : 0;
    int big_endian = 0;
    while (*p) {
        char c = *p++;
        if (c == ' ' || c == '\t' || c == '=') continue;
        if (c == '<') { big_endian = 0; continue; }
        if (c == '>') { big_endian = 1; continue; }
        if (c == '!') { (void)iris_pack_get_num(&p, 8); continue; }
        if (c == 'x') { pos += 1; continue; }
        if (c == 'b' || c == 'B') {
            if (pos + 1 > len) return IRIS_NIL;
            return (c == 'b') ? (uint64_t)(int64_t)(int8_t)data[pos] : (uint64_t)data[pos];
        } else if (c == 'h' || c == 'H' || c == 'i' || c == 'I' || c == 'l' || c == 'L' || c == 'j' || c == 'J' || c == 'T') {
            size_t sz = (c == 'h' || c == 'H') ? 2 :
                        (c == 'i' || c == 'I') ? iris_pack_get_num(&p, 4) : 8;
            if (sz > 8 || pos + sz > len) return IRIS_NIL;
            uint64_t v = 0;
            for (size_t k = 0; k < sz; k++) {
                size_t shift = big_endian ? ((sz - 1 - k) * 8) : (k * 8);
                v |= ((uint64_t)data[pos + k]) << shift;
            }
            if ((c == 'h' || c == 'i' || c == 'l' || c == 'j') && sz < 8) {
                uint64_t sign_bit = 1ULL << (sz * 8 - 1);
                if (v & sign_bit) v |= ~(sign_bit - 1);
            }
            return v;
        } else if (c == 'f') {
            if (pos + 4 > len) return IRIS_NIL;
            unsigned char fb[4];
            for (int k = 0; k < 4; k++) fb[k] = big_endian ? data[pos + 3 - k] : data[pos + k];
            float fv = 0.0f;
            memcpy(&fv, fb, 4);
            double dv = (double)fv;
            uint64_t bits = 0;
            memcpy(&bits, &dv, 8);
            return bits;
        } else if (c == 'd' || c == 'n') {
            if (pos + 8 > len) return IRIS_NIL;
            unsigned char db[8];
            for (int k = 0; k < 8; k++) db[k] = big_endian ? data[pos + 7 - k] : data[pos + k];
            uint64_t bits = 0;
            memcpy(&bits, db, 8);
            return bits;
        } else if (c == 'c') {
            size_t sz = iris_pack_get_num(&p, 0);
            if (pos + sz > len) return IRIS_NIL;
            return __iris_std_str_alloc((const char *)(data + pos), sz);
        } else if (c == 'z') {
            size_t start = pos;
            while (pos < len && data[pos] != 0) pos++;
            return __iris_std_str_alloc((const char *)(data + start), pos - start);
        }
    }
    return IRIS_NIL;
}
static int iris_utf8_seq_len(unsigned char c) {
    if ((c & 0x80) == 0) return 1;
    if ((c & 0xE0) == 0xC0) return 2;
    if ((c & 0xF0) == 0xE0) return 3;
    if ((c & 0xF8) == 0xF0) return 4;
    return -1;
}
int64_t __iris_std_utf8_len(uint64_t s_h, int64_t i_1based, int64_t j_1based) {
    if (!is_iris_str(s_h)) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s_h;
    const unsigned char *data = (const unsigned char *)(uintptr_t)(s_h + sizeof(FlatStrHeader));
    int64_t len = (int64_t)hdr->len;
    int64_t start = (i_1based <= 0) ? (i_1based == 0 ? 1 : len + i_1based + 1) : i_1based;
    int64_t end = (j_1based == 0) ? len : (j_1based < 0 ? len + j_1based + 1 : j_1based);
    if (start < 1) start = 1;
    if (end > len) end = len;
    int64_t count = 0;
    int64_t pos = start - 1;
    while (pos < end) {
        int sl = iris_utf8_seq_len(data[pos]);
        if (sl <= 0 || pos + sl > end) return -1;
        for (int k = 1; k < sl; k++) {
            if ((data[pos + k] & 0xC0) != 0x80) return -1;
        }
        count++;
        pos += sl;
    }
    return count;
}
int64_t __iris_std_utf8_codepoint(uint64_t s_h, int64_t i_1based) {
    if (!is_iris_str(s_h)) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s_h;
    const unsigned char *data = (const unsigned char *)(uintptr_t)(s_h + sizeof(FlatStrHeader));
    int64_t len = (int64_t)hdr->len;
    int64_t pos = (i_1based <= 0) ? (i_1based == 0 ? 0 : len + i_1based) : (i_1based - 1);
    if (pos < 0 || pos >= len) return 0;
    unsigned char c = data[pos];
    if ((c & 0x80) == 0) return (int64_t)c;
    if ((c & 0xE0) == 0xC0 && pos + 1 < len) {
        return (int64_t)(((c & 0x1F) << 6) | (data[pos + 1] & 0x3F));
    }
    if ((c & 0xF0) == 0xE0 && pos + 2 < len) {
        return (int64_t)(((c & 0x0F) << 12) | ((data[pos + 1] & 0x3F) << 6) | (data[pos + 2] & 0x3F));
    }
    if ((c & 0xF8) == 0xF0 && pos + 3 < len) {
        return (int64_t)(((c & 0x07) << 18) | ((data[pos + 1] & 0x3F) << 12) | ((data[pos + 2] & 0x3F) << 6) | (data[pos + 3] & 0x3F));
    }
    return (int64_t)c;
}
uint64_t __iris_std_utf8_char(uint64_t cp) {
    char buf[8];
    size_t n = 0;
    if (cp <= 0x7F) {
        buf[n++] = (char)cp;
    } else if (cp <= 0x7FF) {
        buf[n++] = (char)(0xC0 | ((cp >> 6) & 0x1F));
        buf[n++] = (char)(0x80 | (cp & 0x3F));
    } else if (cp <= 0xFFFF) {
        buf[n++] = (char)(0xE0 | ((cp >> 12) & 0x0F));
        buf[n++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        buf[n++] = (char)(0x80 | (cp & 0x3F));
    } else if (cp <= 0x10FFFF) {
        buf[n++] = (char)(0xF0 | ((cp >> 18) & 0x07));
        buf[n++] = (char)(0x80 | ((cp >> 12) & 0x3F));
        buf[n++] = (char)(0x80 | ((cp >> 6) & 0x3F));
        buf[n++] = (char)(0x80 | (cp & 0x3F));
    }
    return __iris_std_str_alloc(buf, n);
}
int64_t __iris_std_utf8_offset(uint64_t s_h, int64_t n, int64_t i_1based) {
    if (!is_iris_str(s_h)) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s_h;
    const unsigned char *data = (const unsigned char *)(uintptr_t)(s_h + sizeof(FlatStrHeader));
    int64_t len = (int64_t)hdr->len;
    int64_t pos = (i_1based == 0) ? (n >= 0 ? 0 : len) : (i_1based < 0 ? len + i_1based + 1 : i_1based - 1);
    if (pos < 0 || pos > len) return 0;
    if (n == 0) {
        while (pos > 0 && (data[pos] & 0xC0) == 0x80) pos--;
        return pos + 1;
    }
    if (n > 0) {
        int64_t count = n - 1;
        while (count > 0 && pos < len) {
            pos++;
            while (pos < len && (data[pos] & 0xC0) == 0x80) pos++;
            count--;
        }
        return (count == 0) ? (pos + 1) : 0;
    } else {
        int64_t count = -n;
        while (count > 0 && pos > 0) {
            pos--;
            while (pos > 0 && (data[pos] & 0xC0) == 0x80) pos--;
            count--;
        }
        return (count == 0) ? (pos + 1) : 0;
    }
}
uint64_t __iris_std_str_dump(uint64_t fn) {
    (void)fn;
    return __iris_std_str_alloc("", 0);
}
void     __iris_std_table_set_n(uint64_t tbl, int64_t n) {
    if (tbl == 0 || tbl == IRIS_NIL) return;
    __iris_std_table_raw_set(tbl, hash_str_slot_c("n", 1), (uint64_t)n);
}
uint64_t __iris_std_io_flush(void) {
    fflush(stdout);
    return 1;
}
uint64_t __iris_std_io_close(uint64_t file_ptr) {
    if (file_ptr == 0 || file_ptr == IRIS_NIL) {
        return (fflush(stdout) == 0) ? 1 : IRIS_NIL;
    }
    return 1;
}
double __iris_std_math_tan(double x) { return tan(x); }
double __iris_std_math_asin(double x) { return asin(x); }
double __iris_std_math_acos(double x) { return acos(x); }
double __iris_std_math_atan(double y, double x) { return atan2(y, x); }
double __iris_std_math_exp(double x) { return exp(x); }
double __iris_std_math_log(double x, double base) { return (base == 0.0) ? log(x) : (log(x) / log(base)); }
double __iris_std_math_deg(double x) { return x * (180.0 / 3.14159265358979323846); }
double __iris_std_math_rad(double x) { return x * (3.14159265358979323846 / 180.0); }
double __iris_std_math_fmod(double x, double y) { return fmod(x, y); }
void   __iris_std_math_randomseed(int64_t seed) { srand((unsigned int)seed); }
double __iris_std_math_random(void) { return (double)rand() / ((double)RAND_MAX + 1.0); }
int64_t __iris_std_math_random_i64(int64_t m, int64_t n) {
    if (m > n) return m;
    return m + (int64_t)((uint64_t)rand() % (uint64_t)(n - m + 1));
}
double __iris_std_os_difftime(int64_t t2, int64_t t1) { return difftime((time_t)t2, (time_t)t1); }
int64_t __iris_std_os_execute(uint64_t cmd) {
    if (cmd == 0 || cmd == IRIS_NIL) return system(NULL) ? 1 : 0;
    const char *s = is_iris_str(cmd) ? __iris_std_str_bytes(cmd) : "";
    return (int64_t)system(s);
}
uint64_t __iris_std_io_read_fmt(uint64_t fmt) {
    char mode = 'l';
    int64_t nbytes = -1;
    if (fmt != 0 && fmt != IRIS_NIL) {
        if (is_iris_str(fmt)) {
            const char *s = __iris_std_str_bytes(fmt);
            if (s[0] == '*') s++;
            if (s[0] == 'n' || s[0] == 'l' || s[0] == 'L' || s[0] == 'a') {
                mode = s[0];
            }
        } else {
            mode = 'b';
            nbytes = (int64_t)fmt;
        }
    }
    if (mode == 'n') {
        char buf[128];
        int c;
        size_t pos = 0;
        int is_flt = 0;
        while ((c = fgetc(stdin)) != EOF && (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f')) {}
        if (c == EOF) return IRIS_NIL;
        if (c == '-' || c == '+') {
            buf[pos++] = (char)c;
            c = fgetc(stdin);
        }
        while (c != EOF && pos < sizeof(buf) - 1) {
            if ((c >= '0' && c <= '9')) {
                buf[pos++] = (char)c;
            } else if ((c == '.' || c == 'e' || c == 'E') && !is_flt) {
                is_flt = 1;
                buf[pos++] = (char)c;
            } else if ((c == '-' || c == '+') && pos > 0 && (buf[pos - 1] == 'e' || buf[pos - 1] == 'E')) {
                buf[pos++] = (char)c;
            } else {
                ungetc(c, stdin);
                break;
            }
            c = fgetc(stdin);
        }
        buf[pos] = '\0';
        if (pos == 0 || (pos == 1 && (buf[0] == '-' || buf[0] == '+'))) return IRIS_NIL;
        if (is_flt) {
            char *endp = NULL;
            double dv = strtod(buf, &endp);
            if (endp == buf) return IRIS_NIL;
            uint64_t bits = 0;
            memcpy(&bits, &dv, sizeof(bits));
            return bits;
        } else {
            char *endp = NULL;
            long long iv = strtoll(buf, &endp, 10);
            if (endp == buf) return IRIS_NIL;
            return (uint64_t)(int64_t)iv;
        }
    } else if (mode == 'a') {
        size_t cap = 4096, len = 0;
        char *buf = (char *)malloc(cap);
        if (!buf) return __iris_std_str_alloc("", 0);
        for (;;) {
            size_t n = fread(buf + len, 1, cap - len, stdin);
            len += n;
            if (n == 0) break;
            if (len == cap) {
                cap *= 2;
                char *nb = (char *)realloc(buf, cap);
                if (!nb) { free(buf); return __iris_std_str_alloc("", 0); }
                buf = nb;
            }
        }
        uint64_t res = __iris_std_str_alloc(buf, len);
        free(buf);
        return res;
    } else if (mode == 'b') {
        if (nbytes <= 0) return __iris_std_str_alloc("", 0);
        char *buf = (char *)malloc((size_t)nbytes);
        if (!buf) return IRIS_NIL;
        size_t n = fread(buf, 1, (size_t)nbytes, stdin);
        if (n == 0) { free(buf); return IRIS_NIL; }
        uint64_t res = __iris_std_str_alloc(buf, n);
        free(buf);
        return res;
    } else {
        size_t cap = 256, len = 0;
        char *buf = (char *)malloc(cap);
        int c;
        if (!buf) return IRIS_NIL;
        while ((c = fgetc(stdin)) != EOF) {
            if (c == '\n') {
                if (mode == 'L') buf[len++] = '\n';
                break;
            }
            if (len + 2 >= cap) {
                cap *= 2;
                char *nb = (char *)realloc(buf, cap);
                if (!nb) { free(buf); return IRIS_NIL; }
                buf = nb;
            }
            buf[len++] = (char)c;
        }
        if (c == EOF && len == 0) { free(buf); return IRIS_NIL; }
        if (mode == 'l' && len > 0 && buf[len - 1] == '\r') len--;
        uint64_t res = __iris_std_str_alloc(buf, len);
        free(buf);
        return res;
    }
}
size_t __iris_std_io_read_line(uint64_t buf, size_t max_len) {
    if (buf == 0 || max_len == 0) return 0;
    char *dest = (char *)(uintptr_t)buf;
    size_t count = 0;
    while (count < max_len - 1) {
        char ch;
        ssize_t rd = read(STDIN_FILENO, &ch, 1);
        if (rd <= 0) break;
        if (ch == '\r') continue;
        if (ch == '\n') break;
        dest[count++] = ch;
    }
    dest[count] = '\0';
    return count;
}
int32_t __iris_std_fs_file_open(uint64_t path, uint32_t flags) {
    if (path == 0) return -1;
    const char *p = (const char *)(uintptr_t)path;
    int cflags = O_RDONLY;
    if (flags & 1) cflags = O_WRONLY | O_CREAT | O_TRUNC;
    else if (flags & 2) cflags = O_RDWR | O_CREAT;
    return open(p, cflags, 0666);
}
int64_t __iris_std_fs_file_read(int32_t fd, uint64_t buf, size_t count) {
    if (buf == 0 || count == 0) return 0;
    return (int64_t)read(fd, (void *)(uintptr_t)buf, count);
}
int64_t __iris_std_fs_file_write(int32_t fd, uint64_t buf, size_t count) {
    if (buf == 0 || count == 0) return 0;
    return (int64_t)write(fd, (const void *)(uintptr_t)buf, count);
}
int32_t __iris_std_fs_file_close(int32_t fd) {
    return close(fd);
}
uint64_t __iris_std_sys_clock_nanos(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ((uint64_t)ts.tv_sec * 1000000000ULL) + (uint64_t)ts.tv_nsec;
}
double __iris_std_os_clock(void) {
    return (double)__iris_std_sys_clock_nanos() / 1e9;
}
int64_t __iris_std_os_time(void) {
    return (int64_t)time(NULL);
}
static void iris_str_to_cstr(uint64_t s, char *out, size_t out_sz);
uint64_t __iris_std_os_getenv(uint64_t name) {
    if (name == 0 || name == IRIS_NIL) return IRIS_NIL;
    char cname[512];
    iris_str_to_cstr(name, cname, sizeof(cname));
    if (cname[0] == '\0') return IRIS_NIL;
    const char *val = getenv(cname);
    if (!val) return IRIS_NIL;
    return __iris_std_str_alloc(val, strlen(val));
}
uint64_t __iris_std_os_date(uint64_t fmt, int64_t t) {
    time_t tv = (t > 0) ? (time_t)t : time(NULL);
    char cfmt[256];
    if (fmt == 0 || fmt == IRIS_NIL) {
        strcpy(cfmt, "%c");
    } else {
        iris_str_to_cstr(fmt, cfmt, sizeof(cfmt));
        if (cfmt[0] == '\0') strcpy(cfmt, "%c");
    }
    const char *p = cfmt;
    struct tm *tm_ptr;
    if (p[0] == '!') {
        p++;
        tm_ptr = gmtime(&tv);
    } else {
        tm_ptr = localtime(&tv);
    }
    if (!tm_ptr) return IRIS_NIL;
    char out[512];
    size_t n = strftime(out, sizeof(out), p, tm_ptr);
    return __iris_std_str_alloc(out, n);
}
uint64_t __iris_std_os_tmpname(void) {
    static uint64_t tmp_seq = 0;
    char buf[128];
    int len = snprintf(buf, sizeof(buf), "/tmp/iris_lua_%d_%llu", (int)getpid(), (unsigned long long)(++tmp_seq));
    if (len < 0) len = 0;
    return __iris_std_str_alloc(buf, (size_t)len);
}
static void iris_str_to_cstr(uint64_t s, char *out, size_t out_sz) {
    if (out_sz == 0) return;
    out[0] = '\0';
    if (s >= (uint64_t)(uintptr_t)s_stack0 && s < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
        const char *bytes = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
        size_t n = hdr->len < (out_sz - 1) ? hdr->len : (out_sz - 1);
        memcpy(out, bytes, n);
        out[n] = '\0';
    }
}
uint64_t __iris_std_os_remove(uint64_t path) {
    char cpath[1024];
    iris_str_to_cstr(path, cpath, sizeof(cpath));
    if (cpath[0] == '\0') return IRIS_NIL;
    return (remove(cpath) == 0) ? 1 : IRIS_NIL;
}
uint64_t __iris_std_os_rename(uint64_t old_path, uint64_t new_path) {
    char cold[1024], cnew[1024];
    iris_str_to_cstr(old_path, cold, sizeof(cold));
    iris_str_to_cstr(new_path, cnew, sizeof(cnew));
    if (cold[0] == '\0' || cnew[0] == '\0') return IRIS_NIL;
    return (rename(cold, cnew) == 0) ? 1 : IRIS_NIL;
}
static uint64_t s_file_write_closure[2] = { 10050, 0 };
static uint64_t s_file_flush_closure[2] = { 10051, 0 };
static uint64_t s_file_close_closure[2] = { 10052, 0 };
static uint64_t s_file_lines_closure[2] = { 10053, 0 };
static uint64_t s_default_input = 0;
static uint64_t s_default_output = 0;
static uint64_t iris_make_file_tbl(FILE *fp) {
    uint64_t tbl = __iris_std_table_alloc(4, 16);
    __iris_std_table_raw_set(tbl, 0, (uint64_t)(uintptr_t)fp);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("write", 5), (uint64_t)(uintptr_t)s_file_write_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("flush", 5), (uint64_t)(uintptr_t)s_file_flush_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("close", 5), (uint64_t)(uintptr_t)s_file_close_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("lines", 5), (uint64_t)(uintptr_t)s_file_lines_closure);
    return tbl;
}
uint64_t __iris_std_io_input(uint64_t arg) {
    if (s_default_input == 0) s_default_input = iris_make_file_tbl(stdin);
    if (arg == 0 || arg == IRIS_NIL) return s_default_input;
    if (is_iris_str(arg)) {
        uint64_t f = __iris_std_io_open(arg, __iris_std_str_alloc("r", 1));
        if (f != IRIS_NIL) s_default_input = f;
        return s_default_input;
    }
    s_default_input = arg;
    return s_default_input;
}
uint64_t __iris_std_io_output(uint64_t arg) {
    if (s_default_output == 0) s_default_output = iris_make_file_tbl(stdout);
    if (arg == 0 || arg == IRIS_NIL) return s_default_output;
    if (is_iris_str(arg)) {
        uint64_t f = __iris_std_io_open(arg, __iris_std_str_alloc("w", 1));
        if (f != IRIS_NIL) s_default_output = f;
        return s_default_output;
    }
    s_default_output = arg;
    return s_default_output;
}
uint64_t __iris_std_io_lines_file(uint64_t path) {
    if (path == 0 || path == IRIS_NIL) {
        if (s_default_input == 0) s_default_input = iris_make_file_tbl(stdin);
        return s_default_input;
    }
    if (is_iris_str(path)) {
        return __iris_std_io_open(path, __iris_std_str_alloc("r", 1));
    }
    return path;
}
uint64_t __iris_std_io_open(uint64_t path, uint64_t mode) {
    char cpath[1024], cmode[32];
    iris_str_to_cstr(path, cpath, sizeof(cpath));
    if (mode == 0 || mode == IRIS_NIL) {
        strcpy(cmode, "r");
    } else {
        iris_str_to_cstr(mode, cmode, sizeof(cmode));
        if (cmode[0] == '\0') strcpy(cmode, "r");
    }
    if (cpath[0] == '\0') return IRIS_NIL;
    FILE *fp = fopen(cpath, cmode);
    if (!fp) return IRIS_NIL;
    uint64_t tbl = __iris_std_table_alloc(4, 16);
    __iris_std_table_raw_set(tbl, 0, (uint64_t)(uintptr_t)fp);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("write", 5), (uint64_t)(uintptr_t)s_file_write_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("flush", 5), (uint64_t)(uintptr_t)s_file_flush_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("close", 5), (uint64_t)(uintptr_t)s_file_close_closure);
    __iris_std_table_raw_set(tbl, hash_str_slot_c("lines", 5), (uint64_t)(uintptr_t)s_file_lines_closure);
    return tbl;
}
uint64_t __iris_std_io_file_write(uint64_t f_tbl, uint64_t s) {
    if (f_tbl == 0 || f_tbl == IRIS_NIL) return IRIS_NIL;
    FILE *fp = (FILE *)(uintptr_t)__iris_std_table_raw_get(f_tbl, 0);
    if (!fp) return IRIS_NIL;
    uint64_t str_h = __iris_std_str_from_any(s);
    if (str_h >= (uint64_t)(uintptr_t)s_stack0 && str_h < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)str_h;
        const char *bytes = (const char *)(uintptr_t)(str_h + sizeof(FlatStrHeader));
        fwrite(bytes, 1, hdr->len, fp);
    }
    return f_tbl;
}
void __iris_std_io_file_flush(uint64_t f_tbl) {
    if (f_tbl == 0 || f_tbl == IRIS_NIL) return;
    FILE *fp = (FILE *)(uintptr_t)__iris_std_table_raw_get(f_tbl, 0);
    if (fp) fflush(fp);
}
uint64_t __iris_std_io_file_close(uint64_t f_tbl) {
    if (f_tbl == 0 || f_tbl == IRIS_NIL) return IRIS_NIL;
    FILE *fp = (FILE *)(uintptr_t)__iris_std_table_raw_get(f_tbl, 0);
    if (!fp) return IRIS_NIL;
    int rc = fclose(fp);
    __iris_std_table_raw_set(f_tbl, 0, 0);
    return (rc == 0) ? 1 : IRIS_NIL;
}
uint64_t __iris_std_io_file_read_line(uint64_t f_tbl) {
    if (f_tbl == 0 || f_tbl == IRIS_NIL) return IRIS_NIL;
    FILE *fp = (FILE *)(uintptr_t)__iris_std_table_raw_get(f_tbl, 0);
    if (!fp) return IRIS_NIL;
    char buf[4096];
    if (!fgets(buf, sizeof(buf), fp)) return IRIS_NIL;
    size_t len = strlen(buf);
    while (len > 0 && (buf[len - 1] == '\n' || buf[len - 1] == '\r')) {
        len--;
    }
    return __iris_std_str_alloc(buf, len);
}
static size_t s_cli_argc = 0;
static const char **s_cli_argv = NULL;
size_t __iris_std_sys_args_count(void) {
    return s_cli_argc;
}
uint64_t __iris_std_sys_args_get(size_t index) {
    if (index >= s_cli_argc || s_cli_argv == NULL) return 0;
    return (uint64_t)(uintptr_t)s_cli_argv[index];
}
void __iris_std_sys_exit(int32_t code) {
    _exit(code);
}
typedef struct {
    const char *src_begin;
    const char *src_end;
    const char *pat_begin;
    const char *pat_end;
    struct {
        const char *init;
        size_t len;
    } capture[16];
    int num_captures;
} LuaMatchState;
static int lua_check_class(int c, int cls) {
    switch (cls) {
        case 'a': return isalpha(c);
        case 'c': return iscntrl(c);
        case 'd': return isdigit(c);
        case 'l': return islower(c);
        case 'p': return ispunct(c);
        case 's': return isspace(c);
        case 'u': return isupper(c);
        case 'w': return isalnum(c);
        case 'x': return isxdigit(c);
        case 'z': return (c == '\0');
        case 'A': return !isalpha(c);
        case 'C': return !iscntrl(c);
        case 'D': return !isdigit(c);
        case 'L': return !islower(c);
        case 'P': return !ispunct(c);
        case 'S': return !isspace(c);
        case 'U': return !isupper(c);
        case 'W': return !isalnum(c);
        case 'X': return !isxdigit(c);
        case 'Z': return (c != '\0');
        default:  return (c == cls);
    }
}
static int lua_match_bracket_class(int c, const char *p, const char *ep) {
    int sig = 1;
    if (p + 1 < ep && *(p + 1) == '^') {
        sig = 0;
        p++;
    }
    p++;
    while (p < ep && *p != ']') {
        if (*p == '%' && p + 1 < ep) {
            p++;
            if (lua_check_class(c, (unsigned char)*p)) return sig;
            p++;
        } else if (p + 2 < ep && *(p + 1) == '-' && *(p + 2) != ']') {
            unsigned char c1 = (unsigned char)*p;
            unsigned char c2 = (unsigned char)*(p + 2);
            if ((unsigned char)c >= c1 && (unsigned char)c <= c2) return sig;
            p += 3;
        } else {
            if ((unsigned char)*p == (unsigned char)c) return sig;
            p++;
        }
    }
    return !sig;
}
static int lua_single_match(int c, const char *p, const char *ep) {
    if (*p == '.') return 1;
    if (*p == '%') return lua_check_class(c, (unsigned char)*(p + 1));
    if (*p == '[') return lua_match_bracket_class(c, p, ep);
    return ((unsigned char)*p == (unsigned char)c);
}
static const char *lua_item_end(const char *p, const char *ep) {
    if (*p == '%') return p + 2 <= ep ? p + 2 : ep;
    if (*p == '[') {
        p++;
        if (p < ep && *p == '^') p++;
        if (p < ep && *p == ']') p++;
        while (p < ep && *p != ']') p++;
        return p < ep ? p + 1 : ep;
    }
    return p + 1;
}
static const char *lua_match_pattern(LuaMatchState *ms, const char *s, const char *p) {
    while (1) {
        if (p == ms->pat_end) return s;
        if (*p == '$' && p + 1 == ms->pat_end) {
            return (s == ms->src_end) ? s : NULL;
        }
        if (*p == '(') {
            if (ms->num_captures < 16) {
                int cid = ms->num_captures++;
                ms->capture[cid].init = s;
                ms->capture[cid].len = (size_t)-1;
                const char *res = lua_match_pattern(ms, s, p + 1);
                if (res) return res;
                ms->num_captures--;
                return NULL;
            }
            p++;
            continue;
        }
        if (*p == ')') {
            for (int i = ms->num_captures - 1; i >= 0; i--) {
                if (ms->capture[i].len == (size_t)-1) {
                    ms->capture[i].len = s - ms->capture[i].init;
                    break;
                }
            }
            p++;
            continue;
        }
        if (*p == '%' && p + 1 < ms->pat_end && *(p + 1) == 'b' && p + 3 < ms->pat_end) {
            char b_open = *(p + 2);
            char b_close = *(p + 3);
            if (s < ms->src_end && *s == b_open) {
                const char *cur = s + 1;
                if (b_open == b_close) {
                    while (cur < ms->src_end && *cur != b_close) cur++;
                    if (cur < ms->src_end) {
                        s = cur + 1;
                        p += 4;
                        continue;
                    }
                } else {
                    int depth = 1;
                    while (cur < ms->src_end) {
                        if (*cur == b_open) depth++;
                        else if (*cur == b_close) {
                            depth--;
                            if (depth == 0) break;
                        }
                        cur++;
                    }
                    if (depth == 0 && cur < ms->src_end) {
                        s = cur + 1;
                        p += 4;
                        continue;
                    }
                }
            }
            return NULL;
        }
        const char *ep = lua_item_end(p, ms->pat_end);
        char modifier = (ep < ms->pat_end) ? *ep : '\0';
        if (modifier == '?' || modifier == '*' || modifier == '+' || modifier == '-') {
            ep++;
            if (modifier == '?') {
                if (s < ms->src_end && lua_single_match((unsigned char)*s, p, ep - 1)) {
                    const char *res = lua_match_pattern(ms, s + 1, ep);
                    if (res) return res;
                }
                return lua_match_pattern(ms, s, ep);
            } else if (modifier == '+') {
                if (s >= ms->src_end || !lua_single_match((unsigned char)*s, p, ep - 1)) return NULL;
                s++;
                modifier = '*';
            }
            if (modifier == '*') {
                const char *s_max = s;
                while (s_max < ms->src_end && lua_single_match((unsigned char)*s_max, p, ep - 1)) {
                    s_max++;
                }
                while (s_max >= s) {
                    const char *res = lua_match_pattern(ms, s_max, ep);
                    if (res) return res;
                    s_max--;
                }
                return NULL;
            } else if (modifier == '-') {
                while (1) {
                    const char *res = lua_match_pattern(ms, s, ep);
                    if (res) return res;
                    if (s < ms->src_end && lua_single_match((unsigned char)*s, p, ep - 1)) {
                        s++;
                    } else {
                        return NULL;
                    }
                }
            }
        } else {
            if (s < ms->src_end && lua_single_match((unsigned char)*s, p, ep)) {
                s++;
                p = ep;
            } else {
                return NULL;
            }
        }
    }
}
uint64_t __iris_std_str_match(uint64_t s, uint64_t pat, int64_t init) {
    if (s == 0 || s == IRIS_NIL || pat == 0 || pat == IRIS_NIL) return IRIS_NIL;
    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)s;
    FlatStrHeader *phdr = (FlatStrHeader *)(uintptr_t)pat;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    const char *p = (const char *)(uintptr_t)(pat + sizeof(FlatStrHeader));
    size_t slen = shdr->len;
    size_t plen = phdr->len;
    if (init < 0) init = (int64_t)slen + init + 1;
    if (init < 1) init = 1;
    size_t start = (size_t)(init - 1);
    if (start > slen) return IRIS_NIL;
    LuaMatchState ms;
    ms.src_begin = src;
    ms.src_end = src + slen;
    ms.pat_begin = p;
    ms.pat_end = p + plen;
    int anchor = (plen > 0 && p[0] == '^');
    if (anchor) {
        ms.pat_begin = p + 1;
        ms.num_captures = 0;
        const char *end = lua_match_pattern(&ms, src + start, ms.pat_begin);
        if (end) {
            if (ms.num_captures > 0 && ms.capture[0].len != (size_t)-1) {
                return __iris_std_str_alloc(ms.capture[0].init, ms.capture[0].len);
            }
            return __iris_std_str_alloc(src + start, end - (src + start));
        }
        return IRIS_NIL;
    }
    for (const char *curr = src + start; curr <= src + slen; curr++) {
        ms.num_captures = 0;
        const char *end = lua_match_pattern(&ms, curr, ms.pat_begin);
        if (end) {
            if (ms.num_captures > 0 && ms.capture[0].len != (size_t)-1) {
                return __iris_std_str_alloc(ms.capture[0].init, ms.capture[0].len);
            }
            return __iris_std_str_alloc(curr, end - curr);
        }
    }
    return IRIS_NIL;
}
uint64_t __iris_std_str_match_multi(uint64_t s, uint64_t pat, int64_t init, uint64_t *out_caps, size_t max_caps) {
    if (s == 0 || s == IRIS_NIL || pat == 0 || pat == IRIS_NIL || out_caps == NULL || max_caps == 0) return 0;
    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)s;
    FlatStrHeader *phdr = (FlatStrHeader *)(uintptr_t)pat;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    const char *p = (const char *)(uintptr_t)(pat + sizeof(FlatStrHeader));
    size_t slen = shdr->len;
    size_t plen = phdr->len;
    if (init < 0) init = (int64_t)slen + init + 1;
    if (init < 1) init = 1;
    size_t start = (size_t)(init - 1);
    if (start > slen) return 0;
    LuaMatchState ms;
    ms.src_begin = src;
    ms.src_end = src + slen;
    ms.pat_begin = p;
    ms.pat_end = p + plen;
    int anchor = (plen > 0 && p[0] == '^');
    const char *match_start = NULL;
    const char *match_end = NULL;
    if (anchor) {
        ms.pat_begin = p + 1;
        ms.num_captures = 0;
        match_end = lua_match_pattern(&ms, src + start, ms.pat_begin);
        if (match_end) match_start = src + start;
    } else {
        for (const char *curr = src + start; curr <= src + slen; curr++) {
            ms.num_captures = 0;
            match_end = lua_match_pattern(&ms, curr, ms.pat_begin);
            if (match_end) {
                match_start = curr;
                break;
            }
        }
    }
    if (!match_end) return 0;
    if (ms.num_captures == 0) {
        out_caps[0] = __iris_std_str_alloc(match_start, (size_t)(match_end - match_start));
        return 1;
    }
    size_t n = (size_t)ms.num_captures;
    if (n > max_caps) n = max_caps;
    for (size_t i = 0; i < n; i++) {
        if (ms.capture[i].len == (size_t)-1) {
            out_caps[i] = IRIS_NIL;
        } else {
            out_caps[i] = __iris_std_str_alloc(ms.capture[i].init, ms.capture[i].len);
        }
    }
    return (uint64_t)n;
}
uint64_t __iris_std_str_char(const uint64_t *args, size_t n) {
    if (args == NULL || n == 0) return __iris_std_str_alloc("", 0);
    char buf[4096];
    size_t count = n < sizeof(buf) ? n : sizeof(buf);
    for (size_t i = 0; i < count; i++) {
        buf[i] = (char)(args[i] & 0xFF);
    }
    return __iris_std_str_alloc(buf, count);
}
uint64_t __iris_std_str_gsub(uint64_t s, uint64_t pat, uint64_t repl, int64_t max_n, int64_t *out_count) {
    if (out_count) *out_count = 0;
    if (!is_iris_str(s) || !is_iris_str(pat)) return s;
    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)s;
    FlatStrHeader *phdr = (FlatStrHeader *)(uintptr_t)pat;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    const char *p = (const char *)(uintptr_t)(pat + sizeof(FlatStrHeader));
    size_t slen = shdr->len;
    size_t plen = phdr->len;
    const char *rptr = "";
    size_t rlen = 0;
    if (is_iris_str(repl)) {
        FlatStrHeader *rhdr = (FlatStrHeader *)(uintptr_t)repl;
        rptr = (const char *)(uintptr_t)(repl + sizeof(FlatStrHeader));
        rlen = rhdr->len;
    }
    int anchor = (plen > 0 && p[0] == '^');
    LuaMatchState ms;
    ms.src_begin = src;
    ms.src_end = src + slen;
    ms.pat_begin = anchor ? (p + 1) : p;
    ms.pat_end = p + plen;
    size_t cap = slen * 2 + 256;
    char *out = (char *)malloc(cap);
    if (!out) return s;
    size_t pos = 0;
    int64_t n_repl = 0;
    const char *curr = src;
    const char *last_end = NULL;
    while (curr <= src + slen && (max_n <= 0 || n_repl < max_n)) {
        ms.num_captures = 0;
        const char *end = lua_match_pattern(&ms, curr, ms.pat_begin);
        if (end && end != last_end) {
            n_repl++;
            for (size_t ri = 0; ri < rlen; ri++) {
                if (rptr[ri] == '%' && ri + 1 < rlen) {
                    ri++;
                    char c = rptr[ri];
                    const char *ins = NULL;
                    size_t ins_len = 0;
                    if (c == '%') {
                        ins = "%";
                        ins_len = 1;
                    } else if (c == '0') {
                        ins = curr;
                        ins_len = (size_t)(end - curr);
                    } else if (c >= '1' && c <= '9') {
                        int idx = c - '1';
                        if (idx < ms.num_captures && ms.capture[idx].len != (size_t)-1) {
                            ins = ms.capture[idx].init;
                            ins_len = ms.capture[idx].len;
                        }
                    }
                    if (ins && ins_len > 0) {
                        if (pos + ins_len + 16 > cap) {
                            cap = (pos + ins_len + 64) * 2;
                            out = (char *)realloc(out, cap);
                        }
                        memcpy(out + pos, ins, ins_len);
                        pos += ins_len;
                    }
                } else {
                    if (pos + 16 > cap) {
                        cap = (pos + 64) * 2;
                        out = (char *)realloc(out, cap);
                    }
                    out[pos++] = rptr[ri];
                }
            }
            last_end = end;
            curr = end;
            if (anchor) break;
            if (curr == end && end == curr) {
                if (curr < src + slen && curr == last_end) {
                }
            }
        } else {
            if (curr >= src + slen) break;
            if (pos + 16 > cap) {
                cap = (pos + 64) * 2;
                out = (char *)realloc(out, cap);
            }
            out[pos++] = *curr++;
            if (anchor) break;
        }
    }
    if (curr < src + slen) {
        size_t rem = (size_t)((src + slen) - curr);
        if (pos + rem + 1 > cap) {
            cap = pos + rem + 1;
            out = (char *)realloc(out, cap);
        }
        memcpy(out + pos, curr, rem);
        pos += rem;
    }
    if (out_count) *out_count = n_repl;
    uint64_t res = __iris_std_str_alloc(out, pos);
    free(out);
    return res;
}
uint64_t __iris_std_str_gmatch_next(uint64_t state_tbl, uint64_t *out_caps, size_t max_caps) {
    if (state_tbl == 0 || state_tbl == IRIS_NIL || out_caps == NULL || max_caps == 0) return 0;
    uint64_t s = __iris_std_table_raw_get(state_tbl, 0);
    uint64_t pat = __iris_std_table_raw_get(state_tbl, 1);
    uint64_t pos_val = __iris_std_table_raw_get(state_tbl, 2);
    if (!is_iris_str(s) || !is_iris_str(pat)) return 0;
    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)s;
    FlatStrHeader *phdr = (FlatStrHeader *)(uintptr_t)pat;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    const char *p = (const char *)(uintptr_t)(pat + sizeof(FlatStrHeader));
    size_t slen = shdr->len;
    size_t plen = phdr->len;
    size_t start = (pos_val == IRIS_NIL) ? 0 : (size_t)pos_val;
    if (start > slen) return 0;
    LuaMatchState ms;
    ms.src_begin = src;
    ms.src_end = src + slen;
    ms.pat_begin = (plen > 0 && p[0] == '^') ? (p + 1) : p;
    ms.pat_end = p + plen;
    for (const char *curr = src + start; curr <= src + slen; curr++) {
        ms.num_captures = 0;
        const char *end = lua_match_pattern(&ms, curr, ms.pat_begin);
        if (end) {
            size_t next_pos = (size_t)(end - src);
            if (next_pos == (size_t)(curr - src)) next_pos++;
            __iris_std_table_raw_set(state_tbl, 2, (uint64_t)next_pos);
            if (ms.num_captures == 0) {
                out_caps[0] = __iris_std_str_alloc(curr, (size_t)(end - curr));
                return 1;
            }
            size_t n = (size_t)ms.num_captures;
            if (n > max_caps) n = max_caps;
            for (size_t i = 0; i < n; i++) {
                out_caps[i] = (ms.capture[i].len == (size_t)-1)
                    ? IRIS_NIL
                    : __iris_std_str_alloc(ms.capture[i].init, ms.capture[i].len);
            }
            return (uint64_t)n;
        }
        if (plen > 0 && p[0] == '^') break;
    }
    __iris_std_table_raw_set(state_tbl, 2, (uint64_t)(slen + 1));
    return 0;
}
uint64_t __iris_std_str_format(uint64_t fmt, uint64_t a1, uint64_t a2, uint64_t a3, uint64_t a4, uint64_t a5) {
    if (fmt == 0 || fmt == IRIS_NIL) return __iris_std_str_alloc("", 0);
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)fmt;
    const char *f = (const char *)(uintptr_t)(fmt + sizeof(FlatStrHeader));
    size_t flen = hdr->len;
    uint64_t args[5] = { a1, a2, a3, a4, a5 };
    int arg_idx = 0;
    char out_buf[8192];
    size_t out_pos = 0;
    for (size_t i = 0; i < flen; i++) {
        if (f[i] == '%' && i + 1 < flen) {
            i++;
            if (f[i] == '%') {
                if (out_pos < sizeof(out_buf) - 1) out_buf[out_pos++] = '%';
                continue;
            }
            char cfmt[32];
            size_t cf_len = 0;
            cfmt[cf_len++] = '%';
            while (i < flen && (f[i] == '-' || f[i] == '+' || f[i] == ' ' || f[i] == '#' || f[i] == '0') && cf_len < 10) {
                cfmt[cf_len++] = f[i++];
            }
            while (i < flen && isdigit((unsigned char)f[i]) && cf_len < 18) {
                cfmt[cf_len++] = f[i++];
            }
            if (i < flen && f[i] == '.' && cf_len < 20) {
                cfmt[cf_len++] = f[i++];
                while (i < flen && isdigit((unsigned char)f[i]) && cf_len < 26) {
                    cfmt[cf_len++] = f[i++];
                }
            }
            if (i >= flen) break;
            char spec = f[i];
            uint64_t val = (arg_idx < 5) ? args[arg_idx++] : 0;
            if (spec == 'd' || spec == 'i' || spec == 'u' || spec == 'x' || spec == 'X' || spec == 'o') {
                int64_t iv;
                if (is_float_bits(val)) {
                    double d;
                    memcpy(&d, &val, sizeof(double));
                    iv = (int64_t)d;
                } else {
                    iv = (int64_t)val;
                }
                cfmt[cf_len++] = 'l';
                cfmt[cf_len++] = spec;
                cfmt[cf_len] = '\0';
                char num_buf[128];
                int nlen = (spec == 'd' || spec == 'i')
                    ? snprintf(num_buf, sizeof(num_buf), cfmt, (long)iv)
                    : snprintf(num_buf, sizeof(num_buf), cfmt, (unsigned long)iv);
                if (nlen > 0 && out_pos + (size_t)nlen < sizeof(out_buf)) {
                    memcpy(out_buf + out_pos, num_buf, (size_t)nlen);
                    out_pos += (size_t)nlen;
                }
            } else if (spec == 's') {
                uint64_t sval = is_iris_str(val) ? val : __iris_std_str_from_any(val);
                FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)sval;
                const char *sptr = (const char *)(uintptr_t)(sval + sizeof(FlatStrHeader));
                size_t sl = shdr->len;
                cfmt[cf_len++] = 's';
                cfmt[cf_len] = '\0';
                if (cf_len == 2) {
                    if (out_pos + sl < sizeof(out_buf)) {
                        memcpy(out_buf + out_pos, sptr, sl);
                        out_pos += sl;
                    }
                } else {
                    char tmp_s[2048];
                    size_t copy_l = sl < sizeof(tmp_s) - 1 ? sl : sizeof(tmp_s) - 1;
                    memcpy(tmp_s, sptr, copy_l);
                    tmp_s[copy_l] = '\0';
                    char fmt_s[4096];
                    int nlen = snprintf(fmt_s, sizeof(fmt_s), cfmt, tmp_s);
                    if (nlen > 0 && out_pos + (size_t)nlen < sizeof(out_buf)) {
                        memcpy(out_buf + out_pos, fmt_s, (size_t)nlen);
                        out_pos += (size_t)nlen;
                    }
                }
            } else if (spec == 'q') {
                if (is_iris_str(val)) {
                    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)val;
                    const char *sptr = (const char *)(uintptr_t)(val + sizeof(FlatStrHeader));
                    size_t sl = shdr->len;
                    if (out_pos < sizeof(out_buf) - 1) out_buf[out_pos++] = '"';
                    for (size_t si = 0; si < sl && out_pos < sizeof(out_buf) - 6; si++) {
                        unsigned char ch = (unsigned char)sptr[si];
                        if (ch == '"' || ch == '\\') {
                            out_buf[out_pos++] = '\\';
                            out_buf[out_pos++] = (char)ch;
                        } else if (ch == '\n') {
                            out_buf[out_pos++] = '\\';
                            out_buf[out_pos++] = 'n';
                        } else if (ch == '\r') {
                            out_buf[out_pos++] = '\\';
                            out_buf[out_pos++] = 'r';
                        } else if (ch == '\t') {
                            out_buf[out_pos++] = '\\';
                            out_buf[out_pos++] = 't';
                        } else if (ch < 32 || ch == 127) {
                            int nlen = snprintf(out_buf + out_pos, sizeof(out_buf) - out_pos, "\\%d", (int)ch);
                            if (nlen > 0) out_pos += (size_t)nlen;
                        } else {
                            out_buf[out_pos++] = (char)ch;
                        }
                    }
                    if (out_pos < sizeof(out_buf) - 1) out_buf[out_pos++] = '"';
                } else {
                    uint64_t sval = __iris_std_str_from_any(val);
                    FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)sval;
                    const char *sptr = (const char *)(uintptr_t)(sval + sizeof(FlatStrHeader));
                    size_t sl = shdr->len;
                    if (out_pos + sl < sizeof(out_buf)) {
                        memcpy(out_buf + out_pos, sptr, sl);
                        out_pos += sl;
                    }
                }
            } else if (spec == 'f' || spec == 'a' || spec == 'A' || spec == 'e' || spec == 'E' || spec == 'g' || spec == 'G') {
                double d = to_double_val(val);
                cfmt[cf_len++] = spec;
                cfmt[cf_len] = '\0';
                char num_buf[128];
                int nlen = snprintf(num_buf, sizeof(num_buf), cfmt, d);
                if (nlen > 0 && out_pos + (size_t)nlen < sizeof(out_buf)) {
                    memcpy(out_buf + out_pos, num_buf, (size_t)nlen);
                    out_pos += (size_t)nlen;
                }
            } else if (spec == 'c') {
                if (out_pos < sizeof(out_buf) - 1) {
                    out_buf[out_pos++] = (char)(val & 0xFF);
                }
            }
        } else {
            if (out_pos < sizeof(out_buf) - 1) {
                out_buf[out_pos++] = f[i];
            }
        }
    }
    out_buf[out_pos] = '\0';
    return __iris_std_str_alloc(out_buf, out_pos);
}
uint64_t __iris_std_lua_load(uint64_t chunk_str) {
    if (!is_iris_str(chunk_str)) return IRIS_NIL;
    uint64_t ptr = __iris_std_stack_alloc(1, 16, 8);
    if (ptr == 0) return IRIS_NIL;
    uint64_t *clos = (uint64_t *)(uintptr_t)ptr;
    clos[0] = 10055;
    clos[1] = chunk_str;
    return ptr;
}
uint64_t __iris_std_lua_load_exec(uint64_t closure_ptr) {
    if (closure_ptr == 0 || closure_ptr == IRIS_NIL) return IRIS_NIL;
    uint64_t *clos = (uint64_t *)(uintptr_t)closure_ptr;
    uint64_t chunk_str = clos[1];
    if (!is_iris_str(chunk_str)) return IRIS_NIL;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)chunk_str;
    const char *s = (const char *)(uintptr_t)(chunk_str + sizeof(FlatStrHeader));
    size_t len = hdr->len;
    size_t i = 0;
    while (i < len && isspace((unsigned char)s[i])) i++;
    if (i + 6 <= len && memcmp(s + i, "return", 6) == 0 && (i + 6 == len || isspace((unsigned char)s[i + 6]) || s[i + 6] == '"' || s[i + 6] == '\'')) {
        i += 6;
        while (i < len && isspace((unsigned char)s[i])) i++;
    }
    if (i >= len) return IRIS_NIL;
    if (s[i] == '"' || s[i] == '\'') {
        char quote = s[i++];
        char buf[8192];
        size_t pos = 0;
        while (i < len && s[i] != quote && pos < sizeof(buf) - 1) {
            if (s[i] == '\\' && i + 1 < len) {
                i++;
                char esc = s[i++];
                if (esc == 'n') buf[pos++] = '\n';
                else if (esc == 'r') buf[pos++] = '\r';
                else if (esc == 't') buf[pos++] = '\t';
                else if (esc == '\\') buf[pos++] = '\\';
                else if (esc == '"') buf[pos++] = '"';
                else if (esc == '\'') buf[pos++] = '\'';
                else if (esc == 'a') buf[pos++] = '\a';
                else if (esc == 'b') buf[pos++] = '\b';
                else if (esc == 'f') buf[pos++] = '\f';
                else if (esc == 'v') buf[pos++] = '\v';
                else if (isdigit((unsigned char)esc)) {
                    int code = esc - '0';
                    if (i < len && isdigit((unsigned char)s[i])) {
                        code = code * 10 + (s[i++] - '0');
                        if (i < len && isdigit((unsigned char)s[i])) {
                            code = code * 10 + (s[i++] - '0');
                        }
                    }
                    buf[pos++] = (char)(code & 0xFF);
                } else if (esc == 'x' && i + 1 < len && isxdigit((unsigned char)s[i]) && isxdigit((unsigned char)s[i + 1])) {
                    char hx[3] = { s[i], s[i + 1], '\0' };
                    i += 2;
                    buf[pos++] = (char)(strtol(hx, NULL, 16) & 0xFF);
                } else {
                    buf[pos++] = esc;
                }
            } else {
                buf[pos++] = s[i++];
            }
        }
        return __iris_std_str_alloc(buf, pos);
    }
    if (i + 4 <= len && memcmp(s + i, "true", 4) == 0) return 1;
    if (i + 5 <= len && memcmp(s + i, "false", 5) == 0) return 0;
    if (i + 3 <= len && memcmp(s + i, "nil", 3) == 0) return IRIS_NIL;
    char nbuf[128];
    size_t nlen = (len - i < sizeof(nbuf) - 1) ? (len - i) : (sizeof(nbuf) - 1);
    memcpy(nbuf, s + i, nlen);
    nbuf[nlen] = '\0';
    char *endp = NULL;
    double d = strtod(nbuf, &endp);
    if (endp != nbuf) {
        uint64_t bits;
        memcpy(&bits, &d, sizeof(double));
        return bits;
    }
    return IRIS_NIL;
}
uint64_t __iris_std_str_upper(uint64_t s) {
    if (s == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    size_t len = hdr->len;
    char *buf = (char *)malloc(len + 1);
    if (!buf) return 0;
    for (size_t i = 0; i < len; i++) {
        buf[i] = (char)toupper((unsigned char)src[i]);
    }
    buf[len] = '\0';
    uint64_t res = __iris_std_str_alloc(buf, len);
    free(buf);
    return res;
}
uint64_t __iris_std_str_lower(uint64_t s) {
    if (s == 0) return 0;
    FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)s;
    const char *src = (const char *)(uintptr_t)(s + sizeof(FlatStrHeader));
    size_t len = hdr->len;
    char *buf = (char *)malloc(len + 1);
    if (!buf) return 0;
    for (size_t i = 0; i < len; i++) {
        buf[i] = (char)tolower((unsigned char)src[i]);
    }
    buf[len] = '\0';
    uint64_t res = __iris_std_str_alloc(buf, len);
    free(buf);
    return res;
}
uint64_t __iris_std_sys_type(uint64_t val) {
    if (val == IRIS_NIL) {
        return __iris_std_str_alloc("nil", 3);
    }
    if (val == 0) {
        return __iris_std_str_alloc("number", 6);
    }
    if (val >= (uint64_t)(uintptr_t)s_stack0 && val < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        return __iris_std_str_alloc("string", 6);
    }
    if (val >= (uint64_t)(uintptr_t)s_stack1 && val < (uint64_t)(uintptr_t)(s_stack1 + s_top1)) {
        TableHeader *th = (TableHeader *)(uintptr_t)val;
        if ((th->hash_capacity & (th->hash_capacity - 1)) == 0 && th->hash_capacity >= 8 && th->hash_count <= th->hash_capacity) {
            return __iris_std_str_alloc("table", 5);
        }
        return __iris_std_str_alloc("function", 8);
    }
    uint64_t exp = (val >> 52) & 0x7FF;
    if (exp > 0 && exp < 0x7FF) {
        return __iris_std_str_alloc("number", 6);
    }
    return __iris_std_str_alloc("number", 6);
}
uint64_t __iris_std_str_to_number(uint64_t val) {
    if (val == 0) return 0;
    if (val >= (uint64_t)(uintptr_t)s_stack0 && val < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)val;
        const char *s = (const char *)(uintptr_t)(val + sizeof(FlatStrHeader));
        size_t len = hdr->len;
        if (len == 0) return 0;
        char buf[64];
        if (len >= sizeof(buf)) len = sizeof(buf) - 1;
        memcpy(buf, s, len);
        buf[len] = '\0';
        char *end = NULL;
        if (strchr(buf, '.') || strchr(buf, 'e') || strchr(buf, 'E')) {
            double d = strtod(buf, &end);
            if (end != buf) {
                uint64_t res;
                memcpy(&res, &d, sizeof(double));
                return res;
            }
        }
        int64_t iv = strtoll(buf, &end, 0);
        if (end != buf) {
            return (uint64_t)iv;
        }
        return 0;
    }
    return val;
}
uint64_t __iris_std_sys_assert(uint64_t cond, uint64_t msg) {
    if (cond == 0) {
        if (msg >= (uint64_t)(uintptr_t)s_stack0 && msg < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
            FlatStrHeader *hdr = (FlatStrHeader *)(uintptr_t)msg;
            const char *s = (const char *)(uintptr_t)(msg + sizeof(FlatStrHeader));
            fprintf(stderr, "assertion failed: %.*s\n", (int)hdr->len, s);
        } else {
            fprintf(stderr, "assertion failed!\n");
        }
        exit(1);
    }
    return cond;
}
uint64_t __iris_std_table_concat(uint64_t tbl_ptr, uint64_t sep_ptr) {
    if (tbl_ptr == 0) return __iris_std_str_alloc("", 0);
    TableHeader *hdr = (TableHeader *)(uintptr_t)tbl_ptr;
    const char *sep = "";
    size_t sep_len = 0;
    if (sep_ptr >= (uint64_t)(uintptr_t)s_stack0 && sep_ptr < (uint64_t)(uintptr_t)(s_stack0 + s_top0)) {
        FlatStrHeader *sephdr = (FlatStrHeader *)(uintptr_t)sep_ptr;
        sep = (const char *)(uintptr_t)(sep_ptr + sizeof(FlatStrHeader));
        sep_len = sephdr->len;
    }
    size_t cap = 4096;
    size_t pos = 0;
    char *buf = (char *)malloc(cap);
    if (!buf) return __iris_std_str_alloc("", 0);
    uint64_t *arr = get_table_arr(hdr, tbl_ptr);
    size_t count = hdr->array_capacity;
    size_t i;
    for (i = 0; i < count; i++) {
        uint64_t val = arr[i];
        if (val == 0) {
            val = __iris_std_table_raw_get(tbl_ptr, (uint64_t)i);
        }
        if (val == 0 || val == IRIS_NIL) break;
        uint64_t sval = __iris_std_str_from_any(val);
        FlatStrHeader *shdr = (FlatStrHeader *)(uintptr_t)sval;
        const char *sptr = (const char *)(uintptr_t)(sval + sizeof(FlatStrHeader));
        size_t slen = shdr->len;
        size_t needed = pos + slen + sep_len + 1;
        if (needed > cap) {
            cap = needed * 2;
            buf = (char *)realloc(buf, cap);
        }
        if (i > 0 && sep_len > 0) {
            memcpy(buf + pos, sep, sep_len);
            pos += sep_len;
        }
        memcpy(buf + pos, sptr, slen);
        pos += slen;
    }
    buf[pos] = '\0';
    uint64_t res = __iris_std_str_alloc(buf, pos);
    free(buf);
    return res;
}
uint64_t __iris_std_table_unpack(uint64_t tbl_ptr, uint64_t *out_args, size_t max_count) {
    if (tbl_ptr == 0 || out_args == NULL || max_count == 0) return 0;
    TableHeader *hdr = (TableHeader *)(uintptr_t)tbl_ptr;
    uint64_t *arr = get_table_arr(hdr, tbl_ptr);
    size_t count = 0;
    for (size_t i = 0; i < max_count && i < hdr->array_length && i < hdr->array_capacity; i++) {
        if (arr[i] == IRIS_NIL) break;
        out_args[i] = arr[i];
        count++;
    }
    return (uint64_t)count;
}
void __iris_std_table_sort(uint64_t tbl_ptr) {
    if (tbl_ptr == 0) return;
    TableHeader *hdr = (TableHeader *)(uintptr_t)tbl_ptr;
    uint64_t *arr = get_table_arr(hdr, tbl_ptr);
    size_t n = (size_t)hdr->array_length;
    if (n > hdr->array_capacity) n = (size_t)hdr->array_capacity;
    for (size_t i = 1; i < n; i++) {
        uint64_t key = arr[i];
        size_t j = i;
        while (j > 0 && __iris_std_val_lt(key, arr[j - 1])) {
            arr[j] = arr[j - 1];
            j--;
        }
        arr[j] = key;
    }
}




#include <pthread.h>

#define IRIS_OWN_FLAG_ACYCLIC       (1u << 0)
#define IRIS_OWN_FLAG_UNIQUE        (1u << 1)
#define IRIS_OWN_FLAG_CYCLE_CAPABLE (1u << 2)
#define IRIS_OWN_FLAG_THREAD_SHARED (1u << 3)
#define IRIS_OWN_FLAG_MMAP          (1u << 7)

#define IRIS_REGION_MAX_IDS     64
#define IRIS_REGION_MAX_DEPTH   64
#define IRIS_DEFAULT_SLAB_SIZE  (64u * 1024u)
#define IRIS_MMAP_THRESHOLD     (16ULL * 1024ULL * 1024ULL)
#define IRIS_FREELIST_CLASSES   8
#define IRIS_SUSPECT_CAP        256

typedef struct IrisSlab {
    uint8_t *ptr;
    uint8_t *end;
    struct IrisSlab *prev;
    size_t capacity;
} IrisSlab;

typedef struct IrisRegionMark {
    IrisSlab *slab;
    uint8_t *cursor;
} IrisRegionMark;

typedef struct IrisRegionState {
    IrisSlab *head;
    IrisRegionMark marks[IRIS_REGION_MAX_DEPTH];
    uint32_t depth;
} IrisRegionState;

typedef struct IrisWeakSlot {
    uint64_t target;
    struct IrisWeakSlot *next;
} IrisWeakSlot;

typedef struct IrisOwnHeader {
    uint32_t refcount;
    uint8_t  flags;
    uint8_t  size_class;
    uint16_t class_id;
    size_t   alloc_bytes;
    IrisWeakSlot *weak;
} IrisOwnHeader;

typedef struct IrisFreeNode {
    struct IrisFreeNode *next;
} IrisFreeNode;

typedef struct IrisTlsMem {
    IrisRegionState regions[IRIS_REGION_MAX_IDS];
    IrisFreeNode *freelists[IRIS_FREELIST_CLASSES];
    IrisOwnHeader *suspects[IRIS_SUSPECT_CAP];
    uint32_t suspect_count;
} IrisTlsMem;

static pthread_key_t g_iris_tls_key;
static pthread_once_t g_iris_tls_once = PTHREAD_ONCE_INIT;

static void iris_free_slab_chain(IrisSlab *s) {
    while (s != NULL) {
        IrisSlab *prev = s->prev;
        free(s);
        s = prev;
    }
}

static void iris_tls_destroy(void *arg) {
    IrisTlsMem *tls = (IrisTlsMem *)arg;
    if (!tls) return;
    for (int i = 0; i < IRIS_REGION_MAX_IDS; i++) {
        iris_free_slab_chain(tls->regions[i].head);
        tls->regions[i].head = NULL;
    }
    for (int c = 0; c < IRIS_FREELIST_CLASSES; c++) {
        IrisFreeNode *n = tls->freelists[c];
        while (n) {
            IrisFreeNode *next = n->next;
            free(n);
            n = next;
        }
        tls->freelists[c] = NULL;
    }
    free(tls);
}

static void iris_tls_init_key(void) {
    pthread_key_create(&g_iris_tls_key, iris_tls_destroy);
}

static inline IrisTlsMem *iris_get_tls(void) {
    pthread_once(&g_iris_tls_once, iris_tls_init_key);
    IrisTlsMem *tls = (IrisTlsMem *)pthread_getspecific(g_iris_tls_key);
    if (__builtin_expect(tls == NULL, 0)) {
        tls = (IrisTlsMem *)calloc(1, sizeof(IrisTlsMem));
        if (tls) {
            pthread_setspecific(g_iris_tls_key, tls);
        }
    }
    return tls;
}

static IrisSlab *iris_slab_new(size_t min_bytes, IrisSlab *prev) {
    size_t cap = IRIS_DEFAULT_SLAB_SIZE;
    if (min_bytes + 64 > cap) {
        cap = (min_bytes + 4095u) & ~(size_t)4095u;
    }
    IrisSlab *s = (IrisSlab *)malloc(sizeof(IrisSlab) + cap);
    if (!s) return NULL;
    uint8_t *base = (uint8_t *)(s + 1);
    s->ptr = base;
    s->end = base + cap;
    s->prev = prev;
    s->capacity = cap;
    return s;
}

__attribute__((noinline, cold))
uint64_t __iris_std_slab_grow(void *slab_slot_ptr, size_t size, size_t align) {
    if (!slab_slot_ptr) return 0;
    IrisSlab **head_ptr = (IrisSlab **)slab_slot_ptr;
    size_t a = align > 0 ? align : 8;
    IrisSlab *ns = iris_slab_new(size + a, *head_ptr);
    if (!ns) return 0;
    *head_ptr = ns;
    uintptr_t p = (uintptr_t)ns->ptr;
    uintptr_t aligned = (p + a - 1u) & ~(a - 1u);
    ns->ptr = (uint8_t *)(aligned + size);
    return (uint64_t)aligned;
}

__attribute__((noinline, cold))
uint64_t __iris_std_tls_slab_grow(void *inline_slab_ptr, size_t size, size_t align) {
    if (!inline_slab_ptr) return 0;
    IrisSlab *inline_slab = (IrisSlab *)inline_slab_ptr;
    size_t a = align > 0 ? align : 8;
    IrisSlab *ns = iris_slab_new(size + a, inline_slab->prev);
    if (!ns) return 0;
    uintptr_t p = (uintptr_t)ns->ptr;
    uintptr_t aligned = (p + a - 1u) & ~(a - 1u);
    inline_slab->ptr = (uint8_t *)(aligned + size);
    inline_slab->end = ns->end;
    inline_slab->prev = ns;
    return (uint64_t)aligned;
}

void __iris_std_free(uint64_t ptr) {
    if (ptr != 0) {
        free((void *)(uintptr_t)ptr);
    }
}

uint64_t __iris_std_region_enter(uint16_t region_id) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls) return 0;
    IrisRegionState *rs = &tls->regions[region_id % IRIS_REGION_MAX_IDS];
    if (!rs->head) {
        rs->head = iris_slab_new(IRIS_DEFAULT_SLAB_SIZE, NULL);
        if (!rs->head) return 0;
    }
    if (rs->depth < IRIS_REGION_MAX_DEPTH) {
        rs->marks[rs->depth].slab = rs->head;
        rs->marks[rs->depth].cursor = rs->head->ptr;
        rs->depth++;
    }
    return (uint64_t)(uintptr_t)rs->head->ptr;
}

uint64_t __iris_std_region_alloc(uint16_t region_id, uint64_t size, uint16_t align) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls) return 0;
    IrisRegionState *rs = &tls->regions[region_id % IRIS_REGION_MAX_IDS];
    if (!rs->head) {
        rs->head = iris_slab_new(size + align, NULL);
        if (!rs->head) return 0;
    }
    size_t a = align > 0 ? (size_t)align : 8;
    size_t sz = (size_t)size;
    IrisSlab *s = rs->head;
    uintptr_t cur = (uintptr_t)s->ptr;
    uintptr_t aligned = (cur + a - 1u) & ~(a - 1u);
    uintptr_t next = aligned + sz;
    if (__builtin_expect(next <= (uintptr_t)s->end, 1)) {
        s->ptr = (uint8_t *)next;
        return (uint64_t)aligned;
    }
    return __iris_std_slab_grow(&rs->head, sz, a);
}

void __iris_std_region_exit(uint16_t region_id) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls) return;
    IrisRegionState *rs = &tls->regions[region_id % IRIS_REGION_MAX_IDS];
    if (rs->depth == 0) return;
    rs->depth--;
    IrisSlab *saved_slab = rs->marks[rs->depth].slab;
    uint8_t *saved_cursor = rs->marks[rs->depth].cursor;
    while (rs->head && rs->head != saved_slab) {
        IrisSlab *prev = rs->head->prev;
        free(rs->head);
        rs->head = prev;
    }
    if (rs->head) {
        rs->head->ptr = saved_cursor;
    }
}

static inline uint8_t iris_size_class(size_t payload_bytes) {
    if (payload_bytes <= 16) return 0;
    if (payload_bytes <= 32) return 1;
    if (payload_bytes <= 64) return 2;
    if (payload_bytes <= 128) return 3;
    if (payload_bytes <= 256) return 4;
    if (payload_bytes <= 512) return 5;
    if (payload_bytes <= 1024) return 6;
    if (payload_bytes <= 4096) return 7;
    return 0xFF;
}

static inline size_t iris_class_bytes(uint8_t sc) {
    static const size_t table[IRIS_FREELIST_CLASSES] = {16, 32, 64, 128, 256, 512, 1024, 4096};
    return sc < IRIS_FREELIST_CLASSES ? table[sc] : 0;
}

static inline IrisOwnHeader *iris_own_hdr(uint64_t ptr) {
    return ((IrisOwnHeader *)(uintptr_t)ptr) - 1;
}

uint64_t __iris_std_own_alloc(uint16_t class_id, uint8_t flags, size_t payload_bytes) {
    size_t sz = payload_bytes > 0 ? payload_bytes : 8;
    if (sz >= IRIS_MMAP_THRESHOLD) {
        size_t total = sizeof(IrisOwnHeader) + sz;
        void *raw = mmap(NULL, total, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (raw == MAP_FAILED) return 0;
        IrisOwnHeader *hdr = (IrisOwnHeader *)raw;
        hdr->refcount = 1;
        hdr->flags = (uint8_t)(flags | IRIS_OWN_FLAG_MMAP);
        hdr->size_class = 0xFF;
        hdr->class_id = class_id;
        hdr->alloc_bytes = total;
        hdr->weak = NULL;
        return (uint64_t)(uintptr_t)(hdr + 1);
    }

    uint8_t sc = iris_size_class(sz);
    IrisOwnHeader *hdr = NULL;
    size_t slot_bytes = sc < IRIS_FREELIST_CLASSES ? iris_class_bytes(sc) : sz;
    size_t total = sizeof(IrisOwnHeader) + slot_bytes;

    if (sc < IRIS_FREELIST_CLASSES && !(flags & IRIS_OWN_FLAG_THREAD_SHARED)) {
        IrisTlsMem *tls = iris_get_tls();
        if (tls && tls->freelists[sc]) {
            IrisFreeNode *node = tls->freelists[sc];
            tls->freelists[sc] = node->next;
            hdr = (IrisOwnHeader *)node;
        }
    }
    if (!hdr) {
        hdr = (IrisOwnHeader *)malloc(total);
        if (!hdr) return 0;
    }
    hdr->refcount = 1;
    hdr->flags = flags;
    hdr->size_class = sc;
    hdr->class_id = class_id;
    hdr->alloc_bytes = total;
    hdr->weak = NULL;
    return (uint64_t)(uintptr_t)(hdr + 1);
}

void __iris_std_own_dup(uint64_t ptr) {
    if (ptr == 0) return;
    IrisOwnHeader *hdr = iris_own_hdr(ptr);
    if (hdr->flags & IRIS_OWN_FLAG_THREAD_SHARED) {
        __atomic_fetch_add(&hdr->refcount, 1u, __ATOMIC_RELAXED);
    } else {
        hdr->refcount++;
    }
}

static void iris_clear_weak_slots(IrisOwnHeader *hdr) {
    IrisWeakSlot *w = hdr->weak;
    while (w) {
        IrisWeakSlot *next = w->next;
        w->target = 0;
        w->next = NULL;
        w = next;
    }
    hdr->weak = NULL;
}

static void iris_record_suspect(IrisOwnHeader *hdr) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls) return;
    for (uint32_t i = 0; i < tls->suspect_count; i++) {
        if (tls->suspects[i] == hdr) return;
    }
    if (tls->suspect_count < IRIS_SUSPECT_CAP) {
        tls->suspects[tls->suspect_count++] = hdr;
    }
}

static void iris_remove_suspect(IrisOwnHeader *hdr) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls || tls->suspect_count == 0) return;
    for (uint32_t i = 0; i < tls->suspect_count; i++) {
        if (tls->suspects[i] == hdr) {
            tls->suspects[i] = tls->suspects[--tls->suspect_count];
            return;
        }
    }
}

void __iris_std_own_drop(uint64_t ptr) {
    if (ptr == 0) return;
    IrisOwnHeader *hdr = iris_own_hdr(ptr);
    uint32_t rc;
    if (hdr->flags & IRIS_OWN_FLAG_THREAD_SHARED) {
        rc = __atomic_sub_fetch(&hdr->refcount, 1u, __ATOMIC_ACQ_REL);
    } else {
        if (hdr->refcount == 0) return;
        rc = --hdr->refcount;
    }
    if (rc == 0) {
        if (hdr->flags & IRIS_OWN_FLAG_CYCLE_CAPABLE) {
            iris_remove_suspect(hdr);
        }
        iris_clear_weak_slots(hdr);
        if (hdr->flags & IRIS_OWN_FLAG_MMAP) {
            munmap(hdr, hdr->alloc_bytes);
            return;
        }
        if (hdr->size_class < IRIS_FREELIST_CLASSES && !(hdr->flags & IRIS_OWN_FLAG_THREAD_SHARED)) {
            IrisTlsMem *tls = iris_get_tls();
            if (tls) {
                IrisFreeNode *node = (IrisFreeNode *)hdr;
                node->next = tls->freelists[hdr->size_class];
                tls->freelists[hdr->size_class] = node;
                return;
            }
        }
        free(hdr);
    } else if (hdr->flags & IRIS_OWN_FLAG_CYCLE_CAPABLE) {
        iris_record_suspect(hdr);
    }
}

uint64_t __iris_std_own_reuse(uint64_t ptr, uint16_t class_id, uint8_t flags, size_t payload_bytes) {
    if (ptr != 0) {
        IrisOwnHeader *hdr = iris_own_hdr(ptr);
        size_t need = sizeof(IrisOwnHeader) + (payload_bytes > 0 ? payload_bytes : 8);
        int is_unique = (hdr->flags & IRIS_OWN_FLAG_UNIQUE) != 0 || hdr->refcount == 1;
        if (is_unique && hdr->alloc_bytes >= need && !(hdr->flags & IRIS_OWN_FLAG_MMAP)) {
            hdr->refcount = 1;
            hdr->flags = flags;
            hdr->class_id = class_id;
            return ptr;
        }
        __iris_std_own_drop(ptr);
    }
    return __iris_std_own_alloc(class_id, flags, payload_bytes);
}

static pthread_mutex_t g_iris_weak_lock = PTHREAD_MUTEX_INITIALIZER;
static IrisWeakSlot *g_iris_weak_pool = NULL;
static size_t g_iris_weak_used = 0;
static size_t g_iris_weak_cap = 0;

uint64_t __iris_std_weak_ref(uint64_t target_ptr) {
    if (target_ptr == 0) return 0;
    IrisOwnHeader *hdr = iris_own_hdr(target_ptr);
    pthread_mutex_lock(&g_iris_weak_lock);
    if (g_iris_weak_used >= g_iris_weak_cap) {
        size_t new_cap = g_iris_weak_cap == 0 ? 64 : g_iris_weak_cap * 2;
        IrisWeakSlot *np = (IrisWeakSlot *)realloc(g_iris_weak_pool, new_cap * sizeof(IrisWeakSlot));
        if (!np) {
            pthread_mutex_unlock(&g_iris_weak_lock);
            return 0;
        }
        g_iris_weak_pool = np;
        g_iris_weak_cap = new_cap;
    }
    IrisWeakSlot *slot = &g_iris_weak_pool[g_iris_weak_used++];
    slot->target = target_ptr;
    slot->next = hdr->weak;
    hdr->weak = slot;
    pthread_mutex_unlock(&g_iris_weak_lock);
    return (uint64_t)(uintptr_t)slot;
}

uint64_t __iris_std_weak_load(uint64_t weak_ptr) {
    if (weak_ptr == 0) return 0;
    IrisWeakSlot *slot = (IrisWeakSlot *)(uintptr_t)weak_ptr;
    return slot->target;
}




size_t __iris_std_collect_cycles(void) {
    IrisTlsMem *tls = iris_get_tls();
    if (!tls || tls->suspect_count == 0) return 0;
    size_t freed = 0;
    uint32_t write = 0;
    for (uint32_t i = 0; i < tls->suspect_count; i++) {
        IrisOwnHeader *hdr = tls->suspects[i];
        if (!hdr) continue;
        if (hdr->refcount == 0) {
            iris_clear_weak_slots(hdr);
            if (hdr->flags & IRIS_OWN_FLAG_MMAP) {
                munmap(hdr, hdr->alloc_bytes);
            } else {
                free(hdr);
            }
            freed++;
        } else {
            tls->suspects[write++] = hdr;
        }
    }
    tls->suspect_count = write;
    return freed;
}

#if defined(__linux__) && __has_include(<vulkan/vulkan.h>)
#include <dlfcn.h>
#define VK_NO_PROTOTYPES
#include <vulkan/vulkan.h>

typedef struct {
    int initialized;
    int available;
    void *lib;
    VkInstance instance;
    VkPhysicalDevice phys;
    VkDevice device;
    VkQueue queue;
    uint32_t queue_family;
    VkCommandPool cmd_pool;
    VkCommandBuffer cmd_buf;
    VkFence fence;
    int fence_pending;
    VkDescriptorPool desc_pool;
    VkDescriptorSetLayout desc_layout;
    VkPipelineLayout pipe_layout;
    VkPipeline pending_pipe;

    PFN_vkGetInstanceProcAddr pfn_vkGetInstanceProcAddr;
    PFN_vkCreateInstance pfn_vkCreateInstance;
    PFN_vkDestroyInstance pfn_vkDestroyInstance;
    PFN_vkEnumeratePhysicalDevices pfn_vkEnumeratePhysicalDevices;
    PFN_vkGetPhysicalDeviceProperties pfn_vkGetPhysicalDeviceProperties;
    PFN_vkGetPhysicalDeviceQueueFamilyProperties pfn_vkGetPhysicalDeviceQueueFamilyProperties;
    PFN_vkGetPhysicalDeviceMemoryProperties pfn_vkGetPhysicalDeviceMemoryProperties;
    PFN_vkCreateDevice pfn_vkCreateDevice;
    PFN_vkDestroyDevice pfn_vkDestroyDevice;
    PFN_vkGetDeviceQueue pfn_vkGetDeviceQueue;
    PFN_vkCreateBuffer pfn_vkCreateBuffer;
    PFN_vkDestroyBuffer pfn_vkDestroyBuffer;
    PFN_vkGetBufferMemoryRequirements pfn_vkGetBufferMemoryRequirements;
    PFN_vkAllocateMemory pfn_vkAllocateMemory;
    PFN_vkFreeMemory pfn_vkFreeMemory;
    PFN_vkBindBufferMemory pfn_vkBindBufferMemory;
    PFN_vkMapMemory pfn_vkMapMemory;
    PFN_vkUnmapMemory pfn_vkUnmapMemory;
    PFN_vkCreateCommandPool pfn_vkCreateCommandPool;
    PFN_vkAllocateCommandBuffers pfn_vkAllocateCommandBuffers;
    PFN_vkBeginCommandBuffer pfn_vkBeginCommandBuffer;
    PFN_vkEndCommandBuffer pfn_vkEndCommandBuffer;
    PFN_vkResetCommandBuffer pfn_vkResetCommandBuffer;
    PFN_vkCreateFence pfn_vkCreateFence;
    PFN_vkWaitForFences pfn_vkWaitForFences;
    PFN_vkResetFences pfn_vkResetFences;
    PFN_vkQueueSubmit pfn_vkQueueSubmit;
    PFN_vkCreateShaderModule pfn_vkCreateShaderModule;
    PFN_vkDestroyShaderModule pfn_vkDestroyShaderModule;
    PFN_vkCreateDescriptorSetLayout pfn_vkCreateDescriptorSetLayout;
    PFN_vkCreatePipelineLayout pfn_vkCreatePipelineLayout;
    PFN_vkCreateComputePipelines pfn_vkCreateComputePipelines;
    PFN_vkDestroyPipeline pfn_vkDestroyPipeline;
    PFN_vkCreateDescriptorPool pfn_vkCreateDescriptorPool;
    PFN_vkAllocateDescriptorSets pfn_vkAllocateDescriptorSets;
    PFN_vkResetDescriptorPool pfn_vkResetDescriptorPool;
    PFN_vkUpdateDescriptorSets pfn_vkUpdateDescriptorSets;
    PFN_vkCmdBindPipeline pfn_vkCmdBindPipeline;
    PFN_vkCmdBindDescriptorSets pfn_vkCmdBindDescriptorSets;
    PFN_vkCmdDispatch pfn_vkCmdDispatch;
} IrisGpuState;

typedef struct {
    int is_vk;
    uint64_t size;
    VkBuffer buffer;
    VkDeviceMemory memory;
    void *host_fallback;
} IrisGpuBuffer;

static IrisGpuState g_iris_gpu = {0};

static uint32_t iris_gpu_find_mem_type(uint32_t filter, VkMemoryPropertyFlags props) {
    VkPhysicalDeviceMemoryProperties mp;
    g_iris_gpu.pfn_vkGetPhysicalDeviceMemoryProperties(g_iris_gpu.phys, &mp);
    for (uint32_t i = 0; i < mp.memoryTypeCount; i++) {
        if ((filter & (1u << i)) && ((mp.memoryTypes[i].propertyFlags & props) == props)) {
            return i;
        }
    }
    return UINT32_MAX;
}

int32_t __iris_std_gpu_init(void) {
    if (g_iris_gpu.initialized) return g_iris_gpu.available ? 0 : -1;
    g_iris_gpu.initialized = 1;

    g_iris_gpu.lib = dlopen("libvulkan.so.1", RTLD_LAZY | RTLD_LOCAL);
    if (!g_iris_gpu.lib) return -1;

    g_iris_gpu.pfn_vkGetInstanceProcAddr =
        (PFN_vkGetInstanceProcAddr)dlsym(g_iris_gpu.lib, "vkGetInstanceProcAddr");
    if (!g_iris_gpu.pfn_vkGetInstanceProcAddr) return -1;

    g_iris_gpu.pfn_vkCreateInstance =
        (PFN_vkCreateInstance)g_iris_gpu.pfn_vkGetInstanceProcAddr(NULL, "vkCreateInstance");
    if (!g_iris_gpu.pfn_vkCreateInstance) return -1;

    VkApplicationInfo app = {0};
    app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
    app.pApplicationName = "iris-standalone";
    app.apiVersion = VK_API_VERSION_1_0;

    VkInstanceCreateInfo ici = {0};
    ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
    ici.pApplicationInfo = &app;

    if (g_iris_gpu.pfn_vkCreateInstance(&ici, NULL, &g_iris_gpu.instance) != VK_SUCCESS) {
        return -1;
    }

#define LOAD_INST(fn) g_iris_gpu.pfn_##fn = (PFN_##fn)g_iris_gpu.pfn_vkGetInstanceProcAddr(g_iris_gpu.instance, #fn)
    LOAD_INST(vkDestroyInstance);
    LOAD_INST(vkEnumeratePhysicalDevices);
    LOAD_INST(vkGetPhysicalDeviceProperties);
    LOAD_INST(vkGetPhysicalDeviceQueueFamilyProperties);
    LOAD_INST(vkGetPhysicalDeviceMemoryProperties);
    LOAD_INST(vkCreateDevice);
    LOAD_INST(vkDestroyDevice);
    LOAD_INST(vkGetDeviceQueue);
    LOAD_INST(vkCreateBuffer);
    LOAD_INST(vkDestroyBuffer);
    LOAD_INST(vkGetBufferMemoryRequirements);
    LOAD_INST(vkAllocateMemory);
    LOAD_INST(vkFreeMemory);
    LOAD_INST(vkBindBufferMemory);
    LOAD_INST(vkMapMemory);
    LOAD_INST(vkUnmapMemory);
    LOAD_INST(vkCreateCommandPool);
    LOAD_INST(vkAllocateCommandBuffers);
    LOAD_INST(vkBeginCommandBuffer);
    LOAD_INST(vkEndCommandBuffer);
    LOAD_INST(vkResetCommandBuffer);
    LOAD_INST(vkCreateFence);
    LOAD_INST(vkWaitForFences);
    LOAD_INST(vkResetFences);
    LOAD_INST(vkQueueSubmit);
    LOAD_INST(vkCreateShaderModule);
    LOAD_INST(vkDestroyShaderModule);
    LOAD_INST(vkCreateDescriptorSetLayout);
    LOAD_INST(vkCreatePipelineLayout);
    LOAD_INST(vkCreateComputePipelines);
    LOAD_INST(vkDestroyPipeline);
    LOAD_INST(vkCreateDescriptorPool);
    LOAD_INST(vkAllocateDescriptorSets);
    LOAD_INST(vkResetDescriptorPool);
    LOAD_INST(vkUpdateDescriptorSets);
    LOAD_INST(vkCmdBindPipeline);
    LOAD_INST(vkCmdBindDescriptorSets);
    LOAD_INST(vkCmdDispatch);
#undef LOAD_INST

    uint32_t dev_count = 0;
    if (g_iris_gpu.pfn_vkEnumeratePhysicalDevices(g_iris_gpu.instance, &dev_count, NULL) != VK_SUCCESS || dev_count == 0) {
        return -1;
    }
    VkPhysicalDevice *devs = (VkPhysicalDevice *)malloc(sizeof(VkPhysicalDevice) * dev_count);
    g_iris_gpu.pfn_vkEnumeratePhysicalDevices(g_iris_gpu.instance, &dev_count, devs);
    g_iris_gpu.phys = devs[0];
    for (uint32_t i = 0; i < dev_count; i++) {
        VkPhysicalDeviceProperties props;
        g_iris_gpu.pfn_vkGetPhysicalDeviceProperties(devs[i], &props);
        if (props.deviceType == VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU) {
            g_iris_gpu.phys = devs[i];
            break;
        }
    }
    free(devs);

    uint32_t qf_count = 0;
    g_iris_gpu.pfn_vkGetPhysicalDeviceQueueFamilyProperties(g_iris_gpu.phys, &qf_count, NULL);
    VkQueueFamilyProperties *qfs = (VkQueueFamilyProperties *)malloc(sizeof(VkQueueFamilyProperties) * qf_count);
    g_iris_gpu.pfn_vkGetPhysicalDeviceQueueFamilyProperties(g_iris_gpu.phys, &qf_count, qfs);
    uint32_t chosen = UINT32_MAX;
    for (uint32_t i = 0; i < qf_count; i++) {
        if (qfs[i].queueFlags & VK_QUEUE_COMPUTE_BIT) {
            chosen = i;
            break;
        }
    }
    free(qfs);
    if (chosen == UINT32_MAX) return -1;
    g_iris_gpu.queue_family = chosen;

    float prio = 1.0f;
    VkDeviceQueueCreateInfo qci = {0};
    qci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
    qci.queueFamilyIndex = chosen;
    qci.queueCount = 1;
    qci.pQueuePriorities = &prio;

    VkDeviceCreateInfo dci = {0};
    dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
    dci.queueCreateInfoCount = 1;
    dci.pQueueCreateInfos = &qci;

    if (g_iris_gpu.pfn_vkCreateDevice(g_iris_gpu.phys, &dci, NULL, &g_iris_gpu.device) != VK_SUCCESS) {
        return -1;
    }
    g_iris_gpu.pfn_vkGetDeviceQueue(g_iris_gpu.device, chosen, 0, &g_iris_gpu.queue);

    VkCommandPoolCreateInfo cpci = {0};
    cpci.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
    cpci.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
    cpci.queueFamilyIndex = chosen;
    if (g_iris_gpu.pfn_vkCreateCommandPool(g_iris_gpu.device, &cpci, NULL, &g_iris_gpu.cmd_pool) != VK_SUCCESS) {
        return -1;
    }

    VkCommandBufferAllocateInfo cbai = {0};
    cbai.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
    cbai.commandPool = g_iris_gpu.cmd_pool;
    cbai.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
    cbai.commandBufferCount = 1;
    if (g_iris_gpu.pfn_vkAllocateCommandBuffers(g_iris_gpu.device, &cbai, &g_iris_gpu.cmd_buf) != VK_SUCCESS) {
        return -1;
    }

    VkFenceCreateInfo fci = {0};
    fci.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
    if (g_iris_gpu.pfn_vkCreateFence(g_iris_gpu.device, &fci, NULL, &g_iris_gpu.fence) != VK_SUCCESS) {
        return -1;
    }

    VkDescriptorSetLayoutBinding binding = {0};
    binding.binding = 0;
    binding.descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
    binding.descriptorCount = 1;
    binding.stageFlags = VK_SHADER_STAGE_COMPUTE_BIT;

    VkDescriptorSetLayoutCreateInfo dslci = {0};
    dslci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO;
    dslci.bindingCount = 1;
    dslci.pBindings = &binding;
    if (g_iris_gpu.pfn_vkCreateDescriptorSetLayout(g_iris_gpu.device, &dslci, NULL, &g_iris_gpu.desc_layout) != VK_SUCCESS) {
        return -1;
    }

    VkPipelineLayoutCreateInfo plci = {0};
    plci.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
    plci.setLayoutCount = 1;
    plci.pSetLayouts = &g_iris_gpu.desc_layout;
    if (g_iris_gpu.pfn_vkCreatePipelineLayout(g_iris_gpu.device, &plci, NULL, &g_iris_gpu.pipe_layout) != VK_SUCCESS) {
        return -1;
    }

    VkDescriptorPoolSize dps = {0};
    dps.type = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
    dps.descriptorCount = 16;
    VkDescriptorPoolCreateInfo dpci = {0};
    dpci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO;
    dpci.maxSets = 16;
    dpci.poolSizeCount = 1;
    dpci.pPoolSizes = &dps;
    if (g_iris_gpu.pfn_vkCreateDescriptorPool(g_iris_gpu.device, &dpci, NULL, &g_iris_gpu.desc_pool) != VK_SUCCESS) {
        return -1;
    }

    g_iris_gpu.available = 1;
    return 0;
}

int32_t __iris_std_gpu_available(void) {
    if (!g_iris_gpu.initialized) __iris_std_gpu_init();
    return g_iris_gpu.available;
}

uint64_t __iris_std_gpu_alloc(uint64_t bytes) {
    if (bytes == 0) bytes = 4;
    if (!g_iris_gpu.initialized) __iris_std_gpu_init();

    IrisGpuBuffer *buf = (IrisGpuBuffer *)calloc(1, sizeof(IrisGpuBuffer));
    if (!buf) return 0;
    buf->size = bytes;

    if (g_iris_gpu.available) {
        VkBufferCreateInfo bci = {0};
        bci.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
        bci.size = bytes;
        bci.usage = VK_BUFFER_USAGE_STORAGE_BUFFER_BIT | VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT;
        bci.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
        if (g_iris_gpu.pfn_vkCreateBuffer(g_iris_gpu.device, &bci, NULL, &buf->buffer) == VK_SUCCESS) {
            VkMemoryRequirements req;
            g_iris_gpu.pfn_vkGetBufferMemoryRequirements(g_iris_gpu.device, buf->buffer, &req);
            uint32_t mt = iris_gpu_find_mem_type(
                req.memoryTypeBits,
                VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
            );
            if (mt != UINT32_MAX) {
                VkMemoryAllocateInfo mai = {0};
                mai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
                mai.allocationSize = req.size;
                mai.memoryTypeIndex = mt;
                if (g_iris_gpu.pfn_vkAllocateMemory(g_iris_gpu.device, &mai, NULL, &buf->memory) == VK_SUCCESS) {
                    g_iris_gpu.pfn_vkBindBufferMemory(g_iris_gpu.device, buf->buffer, buf->memory, 0);
                    buf->is_vk = 1;
                    return (uint64_t)(uintptr_t)buf;
                }
            }
            g_iris_gpu.pfn_vkDestroyBuffer(g_iris_gpu.device, buf->buffer, NULL);
        }
    }

    buf->host_fallback = calloc(1, (size_t)bytes);
    if (!buf->host_fallback) {
        free(buf);
        return 0;
    }
    return (uint64_t)(uintptr_t)buf;
}

void __iris_std_gpu_free(uint64_t handle) {
    if (!handle) return;
    IrisGpuBuffer *buf = (IrisGpuBuffer *)(uintptr_t)handle;
    if (buf->is_vk && g_iris_gpu.available) {
        __iris_std_gpu_wait();
        g_iris_gpu.pfn_vkDestroyBuffer(g_iris_gpu.device, buf->buffer, NULL);
        g_iris_gpu.pfn_vkFreeMemory(g_iris_gpu.device, buf->memory, NULL);
    } else if (buf->host_fallback) {
        free(buf->host_fallback);
    }
    free(buf);
}

int32_t __iris_std_gpu_copy_to(uint64_t handle, uint64_t host_ptr, uint64_t bytes) {
    if (!handle || !host_ptr) return -1;
    IrisGpuBuffer *buf = (IrisGpuBuffer *)(uintptr_t)handle;
    if (bytes > buf->size) bytes = buf->size;
    if (buf->is_vk && g_iris_gpu.available) {
        void *mapped = NULL;
        if (g_iris_gpu.pfn_vkMapMemory(g_iris_gpu.device, buf->memory, 0, bytes, 0, &mapped) != VK_SUCCESS) {
            return -1;
        }
        memcpy(mapped, (const void *)(uintptr_t)host_ptr, (size_t)bytes);
        g_iris_gpu.pfn_vkUnmapMemory(g_iris_gpu.device, buf->memory);
        return 0;
    }
    memcpy(buf->host_fallback, (const void *)(uintptr_t)host_ptr, (size_t)bytes);
    return 0;
}

int32_t __iris_std_gpu_wait(void) {
    if (!g_iris_gpu.available || !g_iris_gpu.fence_pending) return 0;
    VkResult r = g_iris_gpu.pfn_vkWaitForFences(g_iris_gpu.device, 1, &g_iris_gpu.fence, VK_TRUE, UINT64_MAX);
    g_iris_gpu.pfn_vkResetFences(g_iris_gpu.device, 1, &g_iris_gpu.fence);
    g_iris_gpu.fence_pending = 0;
    if (g_iris_gpu.pending_pipe != VK_NULL_HANDLE) {
        g_iris_gpu.pfn_vkDestroyPipeline(g_iris_gpu.device, g_iris_gpu.pending_pipe, NULL);
        g_iris_gpu.pending_pipe = VK_NULL_HANDLE;
    }
    return r == VK_SUCCESS ? 0 : -1;
}

int32_t __iris_std_gpu_copy_from(uint64_t handle, uint64_t host_ptr, uint64_t bytes) {
    if (!handle || !host_ptr) return -1;
    __iris_std_gpu_wait();
    IrisGpuBuffer *buf = (IrisGpuBuffer *)(uintptr_t)handle;
    if (bytes > buf->size) bytes = buf->size;
    if (buf->is_vk && g_iris_gpu.available) {
        void *mapped = NULL;
        if (g_iris_gpu.pfn_vkMapMemory(g_iris_gpu.device, buf->memory, 0, bytes, 0, &mapped) != VK_SUCCESS) {
            return -1;
        }
        memcpy((void *)(uintptr_t)host_ptr, mapped, (size_t)bytes);
        g_iris_gpu.pfn_vkUnmapMemory(g_iris_gpu.device, buf->memory);
        return 0;
    }
    memcpy((void *)(uintptr_t)host_ptr, buf->host_fallback, (size_t)bytes);
    return 0;
}

int32_t __iris_std_gpu_launch(const uint8_t *spirv, uint64_t spirv_bytes, uint32_t gx, uint32_t gy, uint32_t gz, uint64_t buf_handle) {
    if (!g_iris_gpu.initialized) __iris_std_gpu_init();
    if (!g_iris_gpu.available || !spirv || spirv_bytes == 0 || !buf_handle) return -1;
    IrisGpuBuffer *buf = (IrisGpuBuffer *)(uintptr_t)buf_handle;
    if (!buf->is_vk) return -1;

    __iris_std_gpu_wait();

    VkShaderModuleCreateInfo smci = {0};
    smci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    smci.codeSize = (size_t)spirv_bytes;
    smci.pCode = (const uint32_t *)spirv;
    VkShaderModule mod = VK_NULL_HANDLE;
    if (g_iris_gpu.pfn_vkCreateShaderModule(g_iris_gpu.device, &smci, NULL, &mod) != VK_SUCCESS) {
        return -1;
    }

    VkComputePipelineCreateInfo cpci = {0};
    cpci.sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO;
    cpci.stage.sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
    cpci.stage.stage = VK_SHADER_STAGE_COMPUTE_BIT;
    cpci.stage.module = mod;
    cpci.stage.pName = "main";
    cpci.layout = g_iris_gpu.pipe_layout;

    VkPipeline pipe = VK_NULL_HANDLE;
    if (g_iris_gpu.pfn_vkCreateComputePipelines(g_iris_gpu.device, VK_NULL_HANDLE, 1, &cpci, NULL, &pipe) != VK_SUCCESS) {
        g_iris_gpu.pfn_vkDestroyShaderModule(g_iris_gpu.device, mod, NULL);
        return -1;
    }

    g_iris_gpu.pfn_vkResetDescriptorPool(g_iris_gpu.device, g_iris_gpu.desc_pool, 0);
    VkDescriptorSetAllocateInfo dsai = {0};
    dsai.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO;
    dsai.descriptorPool = g_iris_gpu.desc_pool;
    dsai.descriptorSetCount = 1;
    dsai.pSetLayouts = &g_iris_gpu.desc_layout;
    VkDescriptorSet dset = VK_NULL_HANDLE;
    if (g_iris_gpu.pfn_vkAllocateDescriptorSets(g_iris_gpu.device, &dsai, &dset) != VK_SUCCESS) {
        g_iris_gpu.pfn_vkDestroyPipeline(g_iris_gpu.device, pipe, NULL);
        g_iris_gpu.pfn_vkDestroyShaderModule(g_iris_gpu.device, mod, NULL);
        return -1;
    }

    VkDescriptorBufferInfo dbi = {0};
    dbi.buffer = buf->buffer;
    dbi.offset = 0;
    dbi.range = buf->size;
    VkWriteDescriptorSet wds = {0};
    wds.sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET;
    wds.dstSet = dset;
    wds.dstBinding = 0;
    wds.descriptorCount = 1;
    wds.descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
    wds.pBufferInfo = &dbi;
    g_iris_gpu.pfn_vkUpdateDescriptorSets(g_iris_gpu.device, 1, &wds, 0, NULL);

    g_iris_gpu.pfn_vkResetCommandBuffer(g_iris_gpu.cmd_buf, 0);
    VkCommandBufferBeginInfo cbbi = {0};
    cbbi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    cbbi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    g_iris_gpu.pfn_vkBeginCommandBuffer(g_iris_gpu.cmd_buf, &cbbi);
    g_iris_gpu.pfn_vkCmdBindPipeline(g_iris_gpu.cmd_buf, VK_PIPELINE_BIND_POINT_COMPUTE, pipe);
    g_iris_gpu.pfn_vkCmdBindDescriptorSets(g_iris_gpu.cmd_buf, VK_PIPELINE_BIND_POINT_COMPUTE, g_iris_gpu.pipe_layout, 0, 1, &dset, 0, NULL);
    g_iris_gpu.pfn_vkCmdDispatch(g_iris_gpu.cmd_buf, gx ? gx : 1, gy ? gy : 1, gz ? gz : 1);
    g_iris_gpu.pfn_vkEndCommandBuffer(g_iris_gpu.cmd_buf);

    VkSubmitInfo si = {0};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    si.commandBufferCount = 1;
    si.pCommandBuffers = &g_iris_gpu.cmd_buf;
    VkResult sr = g_iris_gpu.pfn_vkQueueSubmit(g_iris_gpu.queue, 1, &si, g_iris_gpu.fence);
    if (sr == VK_SUCCESS) {
        g_iris_gpu.fence_pending = 1;
        g_iris_gpu.pending_pipe = pipe;
        g_iris_gpu.pfn_vkDestroyShaderModule(g_iris_gpu.device, mod, NULL);
        return 0;
    } else {
        g_iris_gpu.pfn_vkDestroyPipeline(g_iris_gpu.device, pipe, NULL);
        g_iris_gpu.pfn_vkDestroyShaderModule(g_iris_gpu.device, mod, NULL);
        return -1;
    }
}

#else
int32_t __iris_std_gpu_init(void) { return -1; }
int32_t __iris_std_gpu_available(void) { return 0; }
uint64_t __iris_std_gpu_alloc(uint64_t bytes) {
    if (bytes == 0) bytes = 4;
    return (uint64_t)(uintptr_t)calloc(1, (size_t)bytes);
}
void __iris_std_gpu_free(uint64_t handle) {
    if (handle) free((void *)(uintptr_t)handle);
}
int32_t __iris_std_gpu_copy_to(uint64_t handle, uint64_t host_ptr, uint64_t bytes) {
    if (!handle || !host_ptr) return -1;
    memcpy((void *)(uintptr_t)handle, (const void *)(uintptr_t)host_ptr, (size_t)bytes);
    return 0;
}
int32_t __iris_std_gpu_copy_from(uint64_t handle, uint64_t host_ptr, uint64_t bytes) {
    if (!handle || !host_ptr) return -1;
    memcpy((void *)(uintptr_t)host_ptr, (const void *)(uintptr_t)handle, (size_t)bytes);
    return 0;
}
int32_t __iris_std_gpu_launch(const uint8_t *spirv, uint64_t spirv_bytes, uint32_t gx, uint32_t gy, uint32_t gz, uint64_t buf_handle) {
    (void)spirv; (void)spirv_bytes; (void)gx; (void)gy; (void)gz; (void)buf_handle;
    return -1;
}
int32_t __iris_std_gpu_wait(void) { return 0; }
#endif

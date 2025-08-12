#ifndef MSVC_COMPAT_H
#define MSVC_COMPAT_H

#ifdef _MSC_VER
#include <intrin.h>
#include <cstdint>

// MSVC compatibility for GCC built-in functions
inline int __builtin_ctz(unsigned int x) {
    unsigned long index;
    if (_BitScanForward(&index, x)) {
        return (int)index;
    }
    return 32; // undefined behavior in GCC when x is 0, but we return 32
}

inline int __builtin_ctzl(unsigned long x) {
    unsigned long index;
    if (_BitScanForward(&index, x)) {
        return (int)index;
    }
    return 32;
}

inline int __builtin_ctzll(unsigned long long x) {
#ifdef _WIN64
    unsigned long index;
    if (_BitScanForward64(&index, x)) {
        return (int)index;
    }
    return 64;
#else
    // 32-bit fallback
    if ((uint32_t)x) {
        return __builtin_ctz((uint32_t)x);
    }
    return 32 + __builtin_ctz((uint32_t)(x >> 32));
#endif
}

inline int __builtin_clz(unsigned int x) {
    unsigned long index;
    if (_BitScanReverse(&index, x)) {
        return 31 - (int)index;
    }
    return 32;
}

inline int __builtin_clzl(unsigned long x) {
    unsigned long index;
    if (_BitScanReverse(&index, x)) {
        return 31 - (int)index;
    }
    return 32;
}

inline int __builtin_clzll(unsigned long long x) {
#ifdef _WIN64
    unsigned long index;
    if (_BitScanReverse64(&index, x)) {
        return 63 - (int)index;
    }
    return 64;
#else
    // 32-bit fallback
    uint32_t hi = (uint32_t)(x >> 32);
    if (hi) {
        return __builtin_clz(hi);
    }
    return 32 + __builtin_clz((uint32_t)x);
#endif
}

inline int __builtin_popcount(unsigned int x) {
    return (int)__popcnt(x);
}

inline int __builtin_popcountl(unsigned long x) {
    return (int)__popcnt(x);
}

inline int __builtin_popcountll(unsigned long long x) {
#ifdef _WIN64
    return (int)__popcnt64(x);
#else
    return __popcnt((uint32_t)x) + __popcnt((uint32_t)(x >> 32));
#endif
}

// Thread-local storage compatibility
#define __thread __declspec(thread)

// Likely/unlikely hints (MSVC doesn't have these, so we make them no-ops)
#define __builtin_expect(expr, value) (expr)

#endif // _MSC_VER

#endif // MSVC_COMPAT_H 
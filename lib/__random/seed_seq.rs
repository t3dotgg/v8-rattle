//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/seed_seq.h

use crate::lib::__algorithm::fill::__Cr_fill_T_T_T_57_ecb6f;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__vector::vector::vector_BigO;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct seed_seq {
    pub __v_: vector_BigO,
}

impl seed_seq {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_BigO::__Cr_dtor_6810b(&raw mut (*this).__v_); }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_u32_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const u32>,
        __last: __wrap_iter<*const u32>,
    ) {
        (*this).__v_ = vector_BigO::new();
        Self::__init___wrap_iter_const_u32_ptr(this, __first, __last);
    }

    #[inline]
    pub unsafe fn _Tp(__x: u32) -> u32 { __x ^ (__x >> 27) }

    pub unsafe fn __init___wrap_iter_const_u32_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const u32>,
        __last: __wrap_iter<*const u32>,
    ) {
        let mut s = __first;
        while !__Cr_op_eq_T_T_1f82b::<u32>(s, __last) {
            vector_BigO::__Cr_push_back_T_780bf(&raw mut (*this).__v_, *s.op_deref() & 0xFFFFFFFF);
            __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut s);
        }
    }

    /// generating functions
    pub unsafe fn generate_u32_ptr(this: *mut Self, __first: *mut u32, __last: *mut u32) {
        if __first != __last {
            __Cr_fill_T_T_T_57_ecb6f::<u32>(__first, __last, &0x8b8b8b8b);
            let n = rt::ptr_diff(__last, __first) as usize;
            let s = vector_BigO::size(&raw const (*this).__v_);
            let t: usize = if n >= 623 {
                11
            } else if n >= 68 {
                7
            } else if n >= 39 {
                5
            } else if n >= 7 {
                3
            } else {
                n.wrapping_sub(1) / 2
            };
            let p = n.wrapping_sub(t) / 2;
            let q = p.wrapping_add(t);
            let m = s.wrapping_add(1).max(n);
            // __k = 0;
            let mut r: u32 =
                1664525u32.wrapping_mul(Self::_Tp(*__first.add(0) ^ *__first.add(p) ^ *__first.add(n.wrapping_sub(1))));
            let p_1 = __first.add(p);
            *p_1 = (*p_1).wrapping_add(r);
            r = r.wrapping_add(s as u32);
            let p_2 = __first.add(q);
            *p_2 = (*p_2).wrapping_add(r);
            *__first.add(0) = r;
            // Initialize indexing terms used with if statements as an optimization to
            // avoid calculating modulo n on every loop iteration for each term.
            let mut kmodn: usize = 0; // __k % __n
            let mut k1modn = n.wrapping_sub(1); // (__k - 1) % __n
            let mut kpmodn: usize = rt::rem(p, n); // (__k + __p) % __n
            let mut kqmodn: usize = rt::rem(q, n); // (__k + __q) % __n
            let mut k: usize = 1;
            while k <= s {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                k1modn = k1modn.wrapping_add(1);
                if k1modn == n {
                    k1modn = 0;
                }
                kpmodn = kpmodn.wrapping_add(1);
                if kpmodn == n {
                    kpmodn = 0;
                }
                kqmodn = kqmodn.wrapping_add(1);
                if kqmodn == n {
                    kqmodn = 0;
                }
                let mut r_2: u32 = 1664525u32
                    .wrapping_mul(Self::_Tp(*__first.add(kmodn) ^ *__first.add(kpmodn) ^ *__first.add(k1modn)));
                let p_3 = __first.add(kpmodn);
                *p_3 = (*p_3).wrapping_add(r_2);
                r_2 = r_2.wrapping_add(
                    (kmodn as u32).wrapping_add(*vector_BigO::op_index(&raw mut (*this).__v_, k.wrapping_sub(1))),
                );
                let p_4 = __first.add(kqmodn);
                *p_4 = (*p_4).wrapping_add(r_2);
                *__first.add(kmodn) = r_2;
                k = k.wrapping_add(1);
            }
            for _ in s.wrapping_add(1)..m {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                k1modn = k1modn.wrapping_add(1);
                if k1modn == n {
                    k1modn = 0;
                }
                kpmodn = kpmodn.wrapping_add(1);
                if kpmodn == n {
                    kpmodn = 0;
                }
                kqmodn = kqmodn.wrapping_add(1);
                if kqmodn == n {
                    kqmodn = 0;
                }
                let mut r_3: u32 = 1664525u32
                    .wrapping_mul(Self::_Tp(*__first.add(kmodn) ^ *__first.add(kpmodn) ^ *__first.add(k1modn)));
                let p_5 = __first.add(kpmodn);
                *p_5 = (*p_5).wrapping_add(r_3);
                r_3 = r_3.wrapping_add(kmodn as u32);
                let p_6 = __first.add(kqmodn);
                *p_6 = (*p_6).wrapping_add(r_3);
                *__first.add(kmodn) = r_3;
            }
            for _ in m..m.wrapping_add(n) {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                k1modn = k1modn.wrapping_add(1);
                if k1modn == n {
                    k1modn = 0;
                }
                kpmodn = kpmodn.wrapping_add(1);
                if kpmodn == n {
                    kpmodn = 0;
                }
                kqmodn = kqmodn.wrapping_add(1);
                if kqmodn == n {
                    kqmodn = 0;
                }
                let mut r_4: u32 = 1566083941u32.wrapping_mul(Self::_Tp(
                    (*__first.add(kmodn)).wrapping_add(*__first.add(kpmodn)).wrapping_add(*__first.add(k1modn)),
                ));
                *__first.add(kpmodn) ^= r_4;
                r_4 = r_4.wrapping_sub(kmodn as u32);
                *__first.add(kqmodn) ^= r_4;
                *__first.add(kmodn) = r_4;
            }
        }
    }
}

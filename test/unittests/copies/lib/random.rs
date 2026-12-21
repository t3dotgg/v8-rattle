//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/mersenne_twister_engine.h, third_party/libc++/src/include/__random/seed_seq.h, third_party/libc++/src/include/__random/uniform_int_distribution.h

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::algorithm::fill;
use crate::lib::bit::__countl_zero_u32;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::random::{
    Mt19937, __independent_bits_engine, seed_seq, uniform_int_distribution, uniform_int_distribution_param_type,
};
use crate::lib::type_traits::false_type;
use crate::lib::vector::vector;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::{Place as _, Ptr, Text as _};

impl Mt19937 {
    #[inline]
    pub unsafe fn construct_from_seed_seq(&self, __q: Ptr<seed_seq>) { self.seed_seed_seq(__q); }

    #[inline]
    pub unsafe fn seed_seed_seq(&self, __q: Ptr<seed_seq>) {
        let k = (1usize + (32 - 1) / 32) as u32;
        rt::local!(ar, [u32; 624]);
        __q.generate(ar.cast(), ar.cast::<u32>().add(624usize.wrapping_mul(k as usize)));
        for __i in 0..624usize {
            *self.__x.p().cast::<usize>().add(__i).m() = (*ar.cast::<u32>().add(__i) & 0xffffffff) as usize;
        }
        let mask: usize = (1 << 31) - 1;
        self.m().__i = 0;
        if (self.__x[0] & !mask) == 0 {
            let mut i: usize = 1;
            while i < 624 {
                if *self.__x.p().cast::<usize>().add(i) != 0 {
                    break;
                }
                i += 1;
            }
            if i == 624 {
                self.m().__x[0] = 1 << (32usize - 1);
            }
        }
        self.__update_all_states();
    }
}

impl seed_seq {
    #[inline]
    pub unsafe fn new(__first: __wrap_iter<Ptr<u32>>, __last: __wrap_iter<Ptr<u32>>) -> Self {
        let this = Self { __v: vector::new() };
        this.__init(__first, __last);
        this
    }

    pub unsafe fn __init(&self, __first: __wrap_iter<Ptr<u32>>, __last: __wrap_iter<Ptr<u32>>) {
        let s = __first;
        while !eq_wrap_iter(s, __last) {
            self.__v.push_back_move(*s.deref() & 0xFFFFFFFF);
            s.inc();
        }
    }

    /// generating functions
    pub unsafe fn generate(&self, __first: Ptr<u32>, __last: Ptr<u32>) {
        if __first != __last {
            fill(__first, __last, Ptr::to(&mut 0x8b8b8b8b));
            let n = rt::ptr_diff(__last, __first) as usize;
            let s = self.__v.size();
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
            let q = p + t;
            let m = s.wrapping_add(1).max(n);
            // __k = 0;
            let mut r: u32 =
                1664525u32.wrapping_mul(Self::_tp(*__first.add(0) ^ *__first.add(p) ^ *__first.add(n.wrapping_sub(1))));
            let p_7 = __first.add(p);
            *p_7.m() = (*p_7).wrapping_add(r);
            r = r.wrapping_add(s as u32);
            let p_2 = __first.add(q);
            *p_2.m() = (*p_2).wrapping_add(r);
            *__first.add(0).m() = r;
            // Initialize indexing terms used with if statements as an optimization to
            // avoid calculating modulo n on every loop iteration for each term.
            let mut kmodn: usize = 0; // __k % __n
            let mut _1modn = n.wrapping_sub(1); // (__k - 1) % __n
            let mut kpmodn: usize = rt::rem(p, n); // (__k + __p) % __n
            let mut kqmodn: usize = rt::rem(q, n); // (__k + __q) % __n
            let mut k: usize = 1;
            while k <= s {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                _1modn = _1modn.wrapping_add(1);
                if _1modn == n {
                    _1modn = 0;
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
                    .wrapping_mul(Self::_tp(*__first.add(kmodn) ^ *__first.add(kpmodn) ^ *__first.add(_1modn)));
                let p_3 = __first.add(kpmodn);
                *p_3.m() = (*p_3).wrapping_add(r_2);
                r_2 = r_2.wrapping_add((kmodn as u32).wrapping_add(*self.__v.index_mut(k.wrapping_sub(1))));
                let p_4 = __first.add(kqmodn);
                *p_4.m() = (*p_4).wrapping_add(r_2);
                *__first.add(kmodn).m() = r_2;
                k = k.wrapping_add(1);
            }
            for _ in s.wrapping_add(1)..m {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                _1modn = _1modn.wrapping_add(1);
                if _1modn == n {
                    _1modn = 0;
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
                    .wrapping_mul(Self::_tp(*__first.add(kmodn) ^ *__first.add(kpmodn) ^ *__first.add(_1modn)));
                let p_3 = __first.add(kpmodn);
                *p_3.m() = (*p_3).wrapping_add(r_2);
                r_2 = r_2.wrapping_add(kmodn as u32);
                let p_4 = __first.add(kqmodn);
                *p_4.m() = (*p_4).wrapping_add(r_2);
                *__first.add(kmodn).m() = r_2;
            }
            for _ in m..m.wrapping_add(n) {
                kmodn = kmodn.wrapping_add(1);
                if kmodn == n {
                    kmodn = 0;
                }
                _1modn = _1modn.wrapping_add(1);
                if _1modn == n {
                    _1modn = 0;
                }
                kpmodn = kpmodn.wrapping_add(1);
                if kpmodn == n {
                    kpmodn = 0;
                }
                kqmodn = kqmodn.wrapping_add(1);
                if kqmodn == n {
                    kqmodn = 0;
                }
                let mut r_2: u32 = 1566083941u32.wrapping_mul(Self::_tp(
                    (*__first.add(kmodn)).wrapping_add(*__first.add(kpmodn)).wrapping_add(*__first.add(_1modn)),
                ));
                *__first.add(kpmodn).m() ^= r_2;
                r_2 = r_2.wrapping_sub(kmodn as u32);
                *__first.add(kqmodn).m() ^= r_2;
                *__first.add(kmodn).m() = r_2;
            }
        }
    }
}

impl __independent_bits_engine<RandomNumberGenerator, usize, u32> {
    /// constructors and seeding functions
    pub unsafe fn construct(&self, __e: Ptr<RandomNumberGenerator>, __w: usize) {
        self.m().__e = __e;
        self.m().__w = __w;
        self.m().__n = (self.__w / 32).wrapping_add((self.__w % 32 != 0) as usize);
        self.m().__w0 = rt::div(self.__w, self.__n);
        if self.__w0 < 64 {
            self.m().__y0 = 4294967296usize.wrapping_shr(self.__w0 as u32).wrapping_shl(self.__w0 as u32);
        } else {
            self.m().__y0 = 0;
        }
        if 4294967296usize.wrapping_sub(self.__y0) > rt::div(self.__y0, self.__n) {
            self.m().__n = self.__n.wrapping_add(1);
            self.m().__w0 = rt::div(self.__w, self.__n);
            if self.__w0 < 64 {
                self.m().__y0 = 4294967296usize.wrapping_shr(self.__w0 as u32).wrapping_shl(self.__w0 as u32);
            } else {
                self.m().__y0 = 0;
            }
        }
        self.m().__n0 = self.__n.wrapping_sub(rt::rem(self.__w, self.__n));
        if self.__w0 < 64 - 1 {
            self.m().__y1 = 4294967296usize
                .wrapping_shr(self.__w0.wrapping_add(1) as u32)
                .wrapping_shl(self.__w0.wrapping_add(1) as u32);
        } else {
            self.m().__y1 = 0;
        }
        self.m().__mask0 = if self.__w0 > 0 { (!0u32).wrapping_shr(32usize.wrapping_sub(self.__w0) as u32) } else { 0 };
        self.m().__mask1 = if self.__w0 < 32 - 1 {
            (!0u32).wrapping_shr(32usize.wrapping_sub(self.__w0.wrapping_add(1)) as u32)
        } else {
            !0
        };
    }

    pub unsafe fn __eval_true_type(&self, p1: false_type) -> usize {
        let w_rt: usize = 64;
        let mut sp: usize = 0;
        let mut k: usize = 0;
        while k < self.__n0 {
            let mut u: u32 = 0;
            loop {
                u = self.__e.call().wrapping_sub(RandomNumberGenerator::min());
                if (u as usize) < self.__y0 {
                    break;
                }
            }
            if self.__w0 < w_rt {
                sp = sp.wrapping_shl(self.__w0 as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add((u & self.__mask0) as usize);
            k += 1;
        }
        let mut k_2 = self.__n0;
        while k_2 < self.__n {
            let mut u: u32 = 0;
            loop {
                u = self.__e.call().wrapping_sub(RandomNumberGenerator::min());
                if (u as usize) < self.__y1 {
                    break;
                }
            }
            if self.__w0 < w_rt.wrapping_sub(1) {
                sp = sp.wrapping_shl(self.__w0.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = sp.wrapping_add((u & self.__mask1) as usize);
            k_2 += 1;
        }
        sp
    }
}

impl __independent_bits_engine<BitGenRef, usize> {
    #[inline]
    pub unsafe fn __eval(&self, p1: false_type) -> usize { self.__e.call() & self.__mask0 }
}

impl __independent_bits_engine<Mt19937, u32, usize> {
    pub unsafe fn __eval_true_type(&self, p1: false_type) -> u32 {
        let w_rt: usize = 32;
        let mut sp: u32 = 0;
        let mut k: usize = 0;
        while k < self.__n0 {
            let mut u: usize = 0;
            loop {
                u = self.__e.call().wrapping_sub(Mt19937::min());
                if u < self.__y0 {
                    break;
                }
            }
            if self.__w0 < w_rt {
                sp = sp.wrapping_shl(self.__w0 as u32);
            } else {
                sp = 0;
            }
            sp = (sp as usize).wrapping_add(u & self.__mask0) as u32;
            k += 1;
        }
        let mut k_2 = self.__n0;
        while k_2 < self.__n {
            let mut u: usize = 0;
            loop {
                u = self.__e.call().wrapping_sub(Mt19937::min());
                if u < self.__y1 {
                    break;
                }
            }
            if self.__w0 < w_rt.wrapping_sub(1) {
                sp = sp.wrapping_shl(self.__w0.wrapping_add(1) as u32);
            } else {
                sp = 0;
            }
            sp = (sp as usize).wrapping_add(u & self.__mask1) as u32;
            k_2 += 1;
        }
        sp
    }
}

impl uniform_int_distribution<i32> {
    /// generating functions
    #[inline]
    pub unsafe fn call(&self, __g: Ptr<Mt19937>) -> i32 { self.call_value(__g, self.__p.p()) }

    pub unsafe fn call_value(&self, __g: Ptr<Mt19937>, __p: Ptr<uniform_int_distribution_param_type<i32>>) -> i32 {
        let rp = (__p.b() as u32).wrapping_sub(__p.a() as u32).wrapping_add(1);
        if rp == 1 {
            return __p.a();
        }
        let dt: usize = 32;
        if rp == 0 {
            rt::local!(t = __independent_bits_engine::<Mt19937, u32, usize>::construct(__g, dt));
            return t.call() as i32;
        }
        let mut w = dt.wrapping_sub(__countl_zero_u32(rp) as usize).wrapping_sub(1);
        if (rp & u32::MAX.wrapping_shr(dt.wrapping_sub(w) as u32)) != 0 {
            w = w.wrapping_add(1);
        }
        rt::local!(e = __independent_bits_engine::<Mt19937, u32, usize>::construct(__g, w));
        let mut u: u32 = 0;
        loop {
            u = e.call();
            if u < rp {
                break;
            }
        }
        (u as i32).wrapping_add(__p.a())
    }
}

//===-- Collection of utils for atan/atan2 ----------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/atan_utils.h

use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;

pub static ATAN_I: rt::Const<[NumberPair_f64; 65]> = rt::Const::new([
    NumberPair_f64 { lo: 0.0, hi: 0.0 },
    NumberPair_f64 { lo: -4.913600136566304e-19, hi: 0.015623728620476831 },
    NumberPair_f64 { lo: -1.188442711587748e-18, hi: 0.031239833430268277 },
    NumberPair_f64 { lo: -1.655677442254952e-19, hi: 0.046840712915969654 },
    NumberPair_f64 { lo: -1.5490756308295046e-18, hi: 0.06241880999595735 },
    NumberPair_f64 { lo: 5.804551873143357e-18, hi: 0.0779666338315423 },
    NumberPair_f64 { lo: -6.2844725995420954e-18, hi: 0.09347678115858947 },
    NumberPair_f64 { lo: 6.8267122072409585e-18, hi: 0.10894195698986579 },
    NumberPair_f64 { lo: -3.1253241424539383e-18, hi: 0.12435499454676144 },
    NumberPair_f64 { lo: -2.9579864247315813e-18, hi: 0.13970887428916365 },
    NumberPair_f64 { lo: 9.585415594114324e-18, hi: 0.15499674192394097 },
    NumberPair_f64 { lo: -3.541164079802125e-18, hi: 0.1702119252854744 },
    NumberPair_f64 { lo: 4.180692268843079e-18, hi: 0.18534794999569476 },
    NumberPair_f64 { lo: 3.1399542871844493e-18, hi: 0.2003985538258785 },
    NumberPair_f64 { lo: 4.738160130078733e-19, hi: 0.21535769969773805 },
    NumberPair_f64 { lo: 1.2313404529142703e-17, hi: 0.23021958727684372 },
    NumberPair_f64 { lo: 1.0698755618734451e-17, hi: 0.24497866312686414 },
    NumberPair_f64 { lo: 1.9238754924615304e-17, hi: 0.2596296294082575 },
    NumberPair_f64 { lo: 8.261353575163773e-18, hi: 0.2741674511196588 },
    NumberPair_f64 { lo: -1.428369957377257e-17, hi: 0.2885873618940774 },
    NumberPair_f64 { lo: -1.1010827903001369e-17, hi: 0.3028848683749714 },
    NumberPair_f64 { lo: -1.893928924292642e-17, hi: 0.31705575320914703 },
    NumberPair_f64 { lo: -7.952610375793799e-18, hi: 0.3310960767041321 },
    NumberPair_f64 { lo: -2.2938804755578304e-17, hi: 0.34500217720710513 },
    NumberPair_f64 { lo: -2.4623815582638635e-17, hi: 0.35877067027057225 },
    NumberPair_f64 { lo: 1.9612311504845653e-17, hi: 0.3723984466767542 },
    NumberPair_f64 { lo: 2.378822732491941e-17, hi: 0.38588266939807375 },
    NumberPair_f64 { lo: 2.246598105617042e-17, hi: 0.39922076957525254 },
    NumberPair_f64 { lo: -1.587652227770689e-17, hi: 0.4124104415973873 },
    NumberPair_f64 { lo: 2.3315530741892885e-17, hi: 0.42544963737004227 },
    NumberPair_f64 { lo: -2.494277030626541e-17, hi: 0.43833655985795783 },
    NumberPair_f64 { lo: -2.2703795229420475e-17, hi: 0.4510696559885235 },
    NumberPair_f64 { lo: 2.2698777452961687e-17, hi: 0.4636476090008061 },
    NumberPair_f64 { lo: 1.4654487332256713e-17, hi: 0.4760693303227612 },
    NumberPair_f64 { lo: -1.1373236189329585e-17, hi: 0.48833395105640554 },
    NumberPair_f64 { lo: -4.7181675085518756e-17, hi: 0.5004408131472942 },
    NumberPair_f64 { lo: -2.5462781472855804e-17, hi: 0.5123894603107377 },
    NumberPair_f64 { lo: 5.520094119641666e-18, hi: 0.5241796287829132 },
    NumberPair_f64 { lo: -4.0637956834825575e-18, hi: 0.5358112379604637 },
    NumberPair_f64 { lo: 4.923709671396255e-17, hi: 0.5472843809874369 },
    NumberPair_f64 { lo: -5.4556305485916264e-18, hi: 0.5585993153435624 },
    NumberPair_f64 { lo: 1.2255062085054184e-17, hi: 0.5697564534829784 },
    NumberPair_f64 { lo: -1.441464378193067e-17, hi: 0.5807563535676704 },
    NumberPair_f64 { lo: 4.920495453686772e-17, hi: 0.5915997103351114 },
    NumberPair_f64 { lo: 2.950430737228402e-17, hi: 0.6022873461349642 },
    NumberPair_f64 { lo: -3.1552061848586226e-17, hi: 0.6128202021652414 },
    NumberPair_f64 { lo: 2.672403885140095e-17, hi: 0.6231993299340659 },
    NumberPair_f64 { lo: -2.7290767436015276e-17, hi: 0.6334258829691446 },
    NumberPair_f64 { lo: 1.5834785051444286e-17, hi: 0.6435011087932844 },
    NumberPair_f64 { lo: 3.5800634857340095e-17, hi: 0.6534263411807619 },
    NumberPair_f64 { lo: -3.076054864429649e-17, hi: 0.6632029927060933 },
    NumberPair_f64 { lo: -1.899315009714705e-17, hi: 0.6728325475937632 },
    NumberPair_f64 { lo: 6.943223671560008e-18, hi: 0.6823165548747481 },
    NumberPair_f64 { lo: -8.117151192285796e-18, hi: 0.6916566218531999 },
    NumberPair_f64 { lo: -1.987626234335816e-17, hi: 0.7008544078844502 },
    NumberPair_f64 { lo: -4.597166450584887e-17, hi: 0.7099116184635249 },
    NumberPair_f64 { lo: -2.1478388444456983e-17, hi: 0.7188299996216245 },
    NumberPair_f64 { lo: 2.569325697391839e-18, hi: 0.7276113326265107 },
    NumberPair_f64 { lo: 3.473937648299457e-17, hi: 0.7362574289814281 },
    NumberPair_f64 { lo: 3.708315849135547e-17, hi: 0.7447701257160751 },
    NumberPair_f64 { lo: -2.4256934659182068e-17, hi: 0.7531512809621944 },
    NumberPair_f64 { lo: 9.850030332752822e-18, hi: 0.7614027698055784 },
    NumberPair_f64 { lo: -3.704991905602721e-17, hi: 0.7695264804056583 },
    NumberPair_f64 { lo: -2.6676490951944502e-17, hi: 0.7775243103733478 },
    NumberPair_f64 { lo: 3.061616997868383e-17, hi: 0.7853981633974483 },
]);

#[inline]
pub unsafe fn atan_eval(x: NumberPair_f64) -> NumberPair_f64 {
    let mut p = NumberPair_f64::new();
    p.hi = x.hi;
    let x_hi_sq: f64 = x.hi * x.hi;
    // c0 ~ x_hi^2 * 1/5 - 1/3
    let c0 = multiply_add(x_hi_sq, 0.2, -0.3333333333333333);
    // c1 ~ x_hi^2 * 1/9 - 1/7
    let c1 = multiply_add(x_hi_sq, 0.1111111111111111, -0.14285714285714285);
    // x_hi^3
    let x_hi_3: f64 = x_hi_sq * x.hi;
    // x_hi^4
    let x_hi_4: f64 = x_hi_sq * x_hi_sq;
    // d0 ~ 1/3 - x_hi^2 / 5 + x_hi^4 / 7 - x_hi^6 / 9
    let d0 = multiply_add(x_hi_4, c1, c0);
    // x_lo - x_lo * x_hi^2 + x_lo * x_hi^4
    let d1 = multiply_add(x_hi_4 - x_hi_sq, x.lo, x.lo);
    // p.lo ~ -x_hi^3/3 + x_hi^5/5 - x_hi^7/7 + x_hi^9/9 +
    //        + x_lo * (1 - x_hi^2 + x_hi^4)
    p.lo = multiply_add(x_hi_3, d0, d1);
    p
}

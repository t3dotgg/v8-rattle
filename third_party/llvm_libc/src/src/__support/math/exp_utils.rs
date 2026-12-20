//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Shared utilities and tables for double-precision exponential functions.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/exp_utils.h
use crate::third_party::llvm_libc::src::src::__support::CPP::optional::{nullopt, optional_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_underflow_except_if_required_f64, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{FPBits_f64, FPRepSem_2_FPBits_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{set_overflow_f64, set_underflow_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::fp_bitwise::scale_exp2_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_accurate_128::{ExpBase192, exp_accurate_128};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

// Rounding tests for 2^hi * (mid + lo) when the output might be denormal. We
// assume further that 1 <= mid < 2, mid + lo < 2, and |lo| << mid.
// Notice that, if 0 < x < 2^-1022,
//   double(2^-1022 + x) - 2^-1022 = double(x).
// So if we scale x up by 2^1022, we can use
//   double(1.0 + 2^1022 * x) - 1.0 to test how x is rounded in denormal range.
#[inline]
pub unsafe fn ziv_test_denorm_0(hi: i32, mid: f64, lo: f64, mut err: f64) -> optional_f64 {
    // Scaling factor = 1/(min normal number) = 2^1022
    let scale_up: i32 = hi.wrapping_add(1022);
    let mid_hi = scale_exp2_f64(mid, scale_up);
    let lo_scaled: f64 = if lo != 0.0 { scale_exp2_f64(lo, scale_up) } else { 0.0 };
    let mut extra_factor: f64 = 0.0;
    let mut scale_down: i32 = -1022;
    // Result is denormal if (mid_hi + lo_scale < 1.0).
    if 1.0 - mid_hi > lo_scaled {
        // Extra rounding step is needed, which adds more rounding errors.
        err += 2.220446049250313e-16;
        extra_factor = 1.0;
        scale_down = -1023;
    }
    // By adding 1.0, the results will have similar rounding points as denormal
    // outputs.
    let err_scaled = scale_exp2_f64(err, scale_up);
    let lo_u: f64 = lo_scaled + err_scaled;
    let lo_l: f64 = lo_scaled - err_scaled;
    let upper: f64 = extra_factor + (mid_hi + lo_u);
    let lower: f64 = extra_factor + (mid_hi + lo_l);
    if expects_bool_condition_bool(upper == lower) {
        return optional_f64::cpp_new_f64_ref_246da(&mut scale_exp2_f64(upper, scale_down));
    }
    optional_f64::new_nullopt_t(nullopt)
}

pub const LOG_2: NumberPair_f64 = NumberPair_f64 { lo: 2.3190468138462996e-17, hi: 0.6931471805599453 };

#[inline(never)]
pub unsafe fn set_exceptional(x: f64) -> f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    // |x| <= 0x1.0p-53 (caller has already checked the exact tiny bound):
    let TINY_BOUND: usize = 0x3ca0_0000_0000_0000;
    if xbits.base.abs().base.uintval() <= TINY_BOUND {
        // b^x ~ 1 + x
        return 1.0 + x;
    }
    // Negative underflow or -inf/nan (caller has already excluded
    // non-underflowing negative inputs):
    if xbits.base.is_neg() {
        // b^(-Inf) = 0
        if xbits.base.base.is_inf() {
            return 0.0;
        }
        // b^(nan) = nan
        // Adding 0.0 to silence signaling nan.
        if xbits.base.base.is_nan() {
            return x + 0.0;
        }
        return set_underflow_f64(Sign::POS);
    }
    // x is finite and positive
    if xbits.base.uintval() < FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
        return set_overflow_f64(Sign::POS);
    }
    // x is +inf or nan
    // Adding `inf` to silence signaling nan.
    x + FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::POS))
}

pub const ROUND_BIAS: f64 = 1572864.5000000002;

pub const ROUND_SHIFT: f64 = 1572864.0;

pub const ROUND_MASK: f64 = f64::from_bits(0xFFFFFFFF00000000);

pub const EXP_N_BITS: i32 = 7;

pub const EXP_SCALE: f64 = 128.0;

pub const EXP_SCALE_INV: f64 = 0.0078125;

pub const EXP_MASK: i32 = 0x7f;

pub static EXP_P_COEFFS: rt::Const<[f64; 4]> =
    rt::Const::new([0.49999999999996786, 0.16666666666665889, 0.041666680840917056, 0.008333335849116903]);

#[inline(always)]
pub unsafe fn exp_poly(u: f64, u2: f64) -> f64 {
    let c0 = multiply_add(u, (*EXP_P_COEFFS.p())[1], (*EXP_P_COEFFS.p())[0]);
    let c1 = multiply_add(u, (*EXP_P_COEFFS.p())[3], (*EXP_P_COEFFS.p())[2]);
    multiply_add(u2, c1, c0)
}

pub const MLOG_2_EXP2_HI: f64 = -0.0054152123482253955;

pub const MLOG_2_EXP2_MID: f64 = 1.0082281460997769e-13;

pub const EXP_ERR_D: f64 = 2.710505431213761e-19;

pub const EXP2_ERR_D: f64 = 5.421010862427522e-20;

pub static EXP2_MID: rt::Const<[NumberPair_f64; 128]> = rt::Const::new([
    NumberPair_f64 { lo: 0.0, hi: 1.0 },
    NumberPair_f64 { lo: 9.499186535455032e-17, hi: 1.0054299011128027 },
    NumberPair_f64 { lo: -1.5234778603368577e-17, hi: 1.0108892860517005 },
    NumberPair_f64 { lo: -5.77217007319966e-17, hi: 1.016378314910953 },
    NumberPair_f64 { lo: 5.109225028973444e-17, hi: 1.0218971486541166 },
    NumberPair_f64 { lo: -4.9560741746453704e-17, hi: 1.0274459491187637 },
    NumberPair_f64 { lo: 7.600838874027088e-18, hi: 1.0330248790212284 },
    NumberPair_f64 { lo: 5.996273788852511e-17, hi: 1.0386341019613787 },
    NumberPair_f64 { lo: 8.551889705537965e-17, hi: 1.0442737824274138 },
    NumberPair_f64 { lo: 5.592937848127003e-17, hi: 1.0499440858006872 },
    NumberPair_f64 { lo: 1.759325738772092e-18, hi: 1.0556451783605572 },
    NumberPair_f64 { lo: -1.1973537085365658e-17, hi: 1.061377227289262 },
    NumberPair_f64 { lo: -7.899853966841582e-17, hi: 1.0671404006768237 },
    NumberPair_f64 { lo: -3.839668843358824e-18, hi: 1.0729348675259756 },
    NumberPair_f64 { lo: -6.656660436056593e-17, hi: 1.0787607977571199 },
    NumberPair_f64 { lo: 3.166152845816346e-17, hi: 1.0846183622133092 },
    NumberPair_f64 { lo: -3.046782079812471e-17, hi: 1.0905077326652577 },
    NumberPair_f64 { lo: -5.919933484449316e-17, hi: 1.0964290818163769 },
    NumberPair_f64 { lo: 5.2660368715706944e-17, hi: 1.102382583307841 },
    NumberPair_f64 { lo: -8.786813845180527e-17, hi: 1.1083684117236787 },
    NumberPair_f64 { lo: 1.0410278456845571e-16, hi: 1.1143867425958924 },
    NumberPair_f64 { lo: -6.201085906554179e-17, hi: 1.1204377524096067 },
    NumberPair_f64 { lo: 5.165856758795457e-17, hi: 1.1265216186082418 },
    NumberPair_f64 { lo: 3.237356166738e-17, hi: 1.1326385195987192 },
    NumberPair_f64 { lo: 8.912812676025408e-17, hi: 1.1387886347566916 },
    NumberPair_f64 { lo: 4.6412898921700107e-17, hi: 1.1449721444318042 },
    NumberPair_f64 { lo: 3.250710218863827e-17, hi: 1.1511892299529827 },
    NumberPair_f64 { lo: -9.1238712311344e-17, hi: 1.1574400736337511 },
    NumberPair_f64 { lo: 3.8292048369240935e-17, hi: 1.1637248587775775 },
    NumberPair_f64 { lo: -1.8477442017900047e-18, hi: 1.1700437696832502 },
    NumberPair_f64 { lo: 5.554203254218079e-17, hi: 1.1763969916502812 },
    NumberPair_f64 { lo: 1.542975430079076e-17, hi: 1.182784710984341 },
    NumberPair_f64 { lo: 3.982015231465646e-17, hi: 1.189207115002721 },
    NumberPair_f64 { lo: 4.6166036704814814e-17, hi: 1.1956643920398273 },
    NumberPair_f64 { lo: 6.644981499252301e-17, hi: 1.202156731452703 },
    NumberPair_f64 { lo: -4.746725945228984e-17, hi: 1.2086843236265816 },
    NumberPair_f64 { lo: -7.712630692681488e-17, hi: 1.215247359980469 },
    NumberPair_f64 { lo: -1.0611021211402691e-16, hi: 1.2218460329727576 },
    NumberPair_f64 { lo: -1.89878163130253e-17, hi: 1.22848053610687 },
    NumberPair_f64 { lo: -1.0755244344307841e-16, hi: 1.2351510639369334 },
    NumberPair_f64 { lo: 4.658027591836937e-17, hi: 1.241857812073484 },
    NumberPair_f64 { lo: -8.261810999021964e-17, hi: 1.2486009771892048 },
    NumberPair_f64 { lo: -6.7113898212968784e-18, hi: 1.255380757024691 },
    NumberPair_f64 { lo: -3.0844648874738465e-17, hi: 1.2621973503942507 },
    NumberPair_f64 { lo: 2.667932131342186e-18, hi: 1.2690509571917332 },
    NumberPair_f64 { lo: 9.91543024421429e-17, hi: 1.275941778396392 },
    NumberPair_f64 { lo: 1.713594918243561e-17, hi: 1.2828700160787783 },
    NumberPair_f64 { lo: 8.949257530897592e-17, hi: 1.2898358734066657 },
    NumberPair_f64 { lo: 2.5382502794888315e-17, hi: 1.2968395546510096 },
    NumberPair_f64 { lo: 8.647675598267871e-17, hi: 1.3038812651919358 },
    NumberPair_f64 { lo: -7.181536135519454e-17, hi: 1.3109612115247644 },
    NumberPair_f64 { lo: -5.4579558271491535e-17, hi: 1.318079601266064 },
    NumberPair_f64 { lo: -2.8587312100388614e-17, hi: 1.3252366431597413 },
    NumberPair_f64 { lo: -5.101586630916744e-17, hi: 1.3324325470831615 },
    NumberPair_f64 { lo: 8.927282594831732e-17, hi: 1.339667524053303 },
    NumberPair_f64 { lo: 3.224065101254679e-17, hi: 1.3469417862329458 },
    NumberPair_f64 { lo: 7.70094837980299e-17, hi: 1.3542555469368927 },
    NumberPair_f64 { lo: 1.533787661270668e-18, hi: 1.3616090206382248 },
    NumberPair_f64 { lo: 9.593797919118849e-17, hi: 1.3690024229745905 },
    NumberPair_f64 { lo: -6.898588935871801e-17, hi: 1.3764359707545302 },
    NumberPair_f64 { lo: -6.770511658794786e-17, hi: 1.383909881963832 },
    NumberPair_f64 { lo: -4.9061748652889893e-17, hi: 1.3914243757719262 },
    NumberPair_f64 { lo: -9.614213209051323e-17, hi: 1.3989796725383112 },
    NumberPair_f64 { lo: 7.034914812136422e-18, hi: 1.4065759938190154 },
    NumberPair_f64 { lo: -9.667293313452913e-17, hi: 1.4142135623730951 },
    NumberPair_f64 { lo: -1.6077828915890244e-17, hi: 1.4218926021691656 },
    NumberPair_f64 { lo: -1.2031642489053655e-17, hi: 1.42961333839197 },
    NumberPair_f64 { lo: -4.2040340164675566e-17, hi: 1.4373759974489824 },
    NumberPair_f64 { lo: -3.0237581349939873e-17, hi: 1.4451808069770467 },
    NumberPair_f64 { lo: -5.779948609396106e-17, hi: 1.4530279958490526 },
    NumberPair_f64 { lo: -5.600377186075216e-17, hi: 1.460917794180647 },
    NumberPair_f64 { lo: 8.465882756533628e-17, hi: 1.4688504333369818 },
    NumberPair_f64 { lo: -3.483994556892796e-17, hi: 1.4768261459394993 },
    NumberPair_f64 { lo: 1.0780086764407481e-16, hi: 1.4848451658727524 },
    NumberPair_f64 { lo: 1.4192920154284036e-17, hi: 1.4929077282912648 },
    NumberPair_f64 { lo: -6.413767275790235e-17, hi: 1.5010140696264256 },
    NumberPair_f64 { lo: -1.016455327754295e-16, hi: 1.5091644275934228 },
    NumberPair_f64 { lo: -4.308699472043341e-17, hi: 1.5173590411982147 },
    NumberPair_f64 { lo: -1.1024941712342561e-16, hi: 1.5255981507445384 },
    NumberPair_f64 { lo: 8.875226844438446e-17, hi: 1.533881997840956 },
    NumberPair_f64 { lo: 7.949834809697621e-17, hi: 1.5422108254079407 },
    NumberPair_f64 { lo: -1.4600706590689385e-17, hi: 1.550584877685 },
    NumberPair_f64 { lo: 3.7812070533575275e-17, hi: 1.559004400237837 },
    NumberPair_f64 { lo: -1.0352061768849722e-16, hi: 1.567469639965553 },
    NumberPair_f64 { lo: -1.0136916471278304e-17, hi: 1.5759808451078865 },
    NumberPair_f64 { lo: -1.9337717034585703e-17, hi: 1.5845382652524937 },
    NumberPair_f64 { lo: -1.0094406542311964e-16, hi: 1.593142151342267 },
    NumberPair_f64 { lo: -6.054917453527784e-17, hi: 1.6017927556826934 },
    NumberPair_f64 { lo: 2.4707192569797888e-17, hi: 1.6104903319492543 },
    NumberPair_f64 { lo: 2.0941334154229092e-17, hi: 1.6192351351948637 },
    NumberPair_f64 { lo: -6.712955084707084e-17, hi: 1.6280274218573478 },
    NumberPair_f64 { lo: 7.698325071319876e-17, hi: 1.6368674497669644 },
    NumberPair_f64 { lo: -1.0125679913674773e-16, hi: 1.645755478153965 },
    NumberPair_f64 { lo: 9.643294303196029e-17, hi: 1.6546917676561943 },
    NumberPair_f64 { lo: 5.8909926967131e-17, hi: 1.6636765803267364 },
    NumberPair_f64 { lo: -5.476715964599563e-17, hi: 1.6727101796415966 },
    NumberPair_f64 { lo: 8.199010020581497e-17, hi: 1.681792830507429 },
    NumberPair_f64 { lo: -9.66967147439488e-17, hi: 1.6909247992693053 },
    NumberPair_f64 { lo: -8.0237193703977e-18, hi: 1.7001063537185235 },
    NumberPair_f64 { lo: -9.868779456632931e-17, hi: 1.709337763100463 },
    NumberPair_f64 { lo: -1.851380418263111e-17, hi: 1.718619298122478 },
    NumberPair_f64 { lo: -1.0750981861204642e-16, hi: 1.7279512309618377 },
    NumberPair_f64 { lo: 3.164389299292957e-17, hi: 1.7373338352737062 },
    NumberPair_f64 { lo: -1.0752290483507515e-16, hi: 1.746767386199169 },
    NumberPair_f64 { lo: 2.960140695448873e-17, hi: 1.7562521603732995 },
    NumberPair_f64 { lo: 9.461315018083268e-17, hi: 1.7657884359332727 },
    NumberPair_f64 { lo: 6.429731796556572e-17, hi: 1.7753764925265212 },
    NumberPair_f64 { lo: 1.5330400121031314e-17, hi: 1.785016611318935 },
    NumberPair_f64 { lo: 1.8227458427912087e-17, hi: 1.7947090750031072 },
    NumberPair_f64 { lo: -5.177222408793318e-17, hi: 1.804454167806624 },
    NumberPair_f64 { lo: -9.969531538920349e-17, hi: 1.8142521755003989 },
    NumberPair_f64 { lo: -1.0159627862277083e-16, hi: 1.8241033854070534 },
    NumberPair_f64 { lo: 3.283107224245627e-17, hi: 1.8340080864093424 },
    NumberPair_f64 { lo: -5.939742026949965e-17, hi: 1.843966568958626 },
    NumberPair_f64 { lo: 9.761887490727594e-17, hi: 1.8539791250833855 },
    NumberPair_f64 { lo: 6.540912680620572e-17, hi: 1.864046048397789 },
    NumberPair_f64 { lo: -6.122763413004143e-17, hi: 1.8741676341103 },
    NumberPair_f64 { lo: -8.226593125533711e-17, hi: 1.8843441790323345 },
    NumberPair_f64 { lo: 3.4034035352165297e-17, hi: 1.8945759815869656 },
    NumberPair_f64 { lo: 6.533857514718279e-17, hi: 1.9048633418176741 },
    NumberPair_f64 { lo: -1.0619946056195963e-16, hi: 1.9152065613971474 },
    NumberPair_f64 { lo: -9.914963769693741e-17, hi: 1.925605943636125 },
    NumberPair_f64 { lo: 1.0332385960676326e-16, hi: 1.9360617934922943 },
    NumberPair_f64 { lo: 6.811022349533877e-17, hi: 1.9465744175792332 },
    NumberPair_f64 { lo: 8.960767791036668e-17, hi: 1.9571441241754002 },
    NumberPair_f64 { lo: -1.0314928011531132e-16, hi: 1.9677712232331759 },
    NumberPair_f64 { lo: 4.0388753109278167e-17, hi: 1.978456026387951 },
    NumberPair_f64 { lo: 8.2051326383692e-18, hi: 1.9891988469672663 },
]);

#[inline(never)]
pub unsafe fn exp_denorm(x: f64, hi: i32, r_hi: f64, lo_u: f64, err_d: f64, log2_base: *const ExpBase192) -> f64 {
    // Exact subnormal power of 2 when x is an integer in [-1074, -1022].
    if log2_base.is_null() && expects_bool_condition_bool(hi as f64 == x) {
        return FPBits_f64::get_val(&FPBits_f64::new_usize_0(1usize.wrapping_shl(hi.wrapping_add(1074) as u32)));
    }
    let mut r_denorm = ziv_test_denorm_0(hi, r_hi, lo_u - err_d, err_d);
    if expects_bool_condition_bool(r_denorm.has_value()) {
        let res = *optional_f64::value(&raw mut r_denorm);
        if expects_bool_condition_bool(FPBits_f64::new_f64_0(res).base.base.is_normal()) {
            return res;
        }
        set_errno_if_required(34);
        raise_underflow_except_if_required_f64();
        return res;
    }
    exp_accurate_128(x, log2_base)
}

#[inline(always)]
pub unsafe fn exp2_eval(x: f64, u: NumberPair_f64, hi: i32, idx: u32, err_d: f64, log2_base: *const ExpBase192) -> f64 {
    let exp2_mid = *(EXP2_MID.p() as *const NumberPair_f64).offset(idx as isize);
    // p ~ (exp(u) - 1 - u) / u^2
    let u2: f64 = u.hi * u.hi;
    let p = exp_poly(u.hi, u2);
    // r_hi = round(exp2_mid.hi * (1 + u.hi))
    let r_hi = multiply_add(exp2_mid.hi, u.hi, exp2_mid.hi);
    // mid_lo ~ exp2_mid.lo * (1 + u.hi)
    let mid_lo = multiply_add(exp2_mid.lo, u.hi, exp2_mid.lo);
    // poly_lo ~ u.lo + u^2 * P(u)
    let poly_lo = multiply_add(u2, p, u.lo);
    // Fold +/-err_d into mid_lo so tail_u, tail_l, and r_lo can be evaluated in
    // parallel:
    //   mid_u = mid_lo + err_d
    //   mid_l = mid_lo - err_d
    let mid_u: f64 = mid_lo + err_d;
    let mid_l: f64 = mid_lo - err_d;
    // tail_{u,l} ~ exp2_mid.hi * (u.lo + u^2 * P(u)) + exp2_mid.lo * (1 + u.hi)
    //              +/- err_d
    let tail_u = multiply_add(exp2_mid.hi, poly_lo, mid_u);
    let tail_l = multiply_add(exp2_mid.hi, poly_lo, mid_l);
    // r_lo = exp2_mid.hi * (1 + u.hi) - r_hi (exact to within 2^-105)
    let r_lo = multiply_add(exp2_mid.hi, u.hi, exp2_mid.hi - r_hi);
    // lo_{u,l} ~ r_lo + tail +/- err_d
    let lo_u: f64 = r_lo + tail_u;
    let lo_l: f64 = r_lo + tail_l;
    // Ziv's rounding test in the current rounding mode:
    let upper: f64 = r_hi + lo_u;
    let lower: f64 = r_hi + lo_l;
    if expects_bool_condition_bool(upper == lower && hi > -1022) {
        return scale_exp2_f64(upper, hi);
    }
    if expects_bool_condition_bool(hi <= -1022) {
        return exp_denorm(x, hi, r_hi, lo_u, err_d, log2_base);
    }
    exp_accurate_128(x, log2_base)
}

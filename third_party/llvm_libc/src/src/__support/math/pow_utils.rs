//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Common utilities and tables for double-precision pow(x, y).
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/pow_utils.h
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::{
    bit_cast_f64_usize, bit_cast_usize_f64, countl_zero_usize, countr_zero_usize, has_single_bit_u32,
};
use crate::third_party::llvm_libc::src::src::__support::CPP::optional::{nullopt, optional_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FEnvImpl::{
    raise_except_if_required, set_errno_if_required,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPLayout_2, FPRepSem_2_FPBits_f64, FPStorage_2,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::except_value_utils::{set_overflow_f64, set_underflow_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::is_integer::{is_integer_f64, is_odd_integer_f64};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::sqrt::sqrt_f64_f64;
use crate::third_party::llvm_libc::src::src::__support::macros::optimization::expects_bool_condition_bool;
use crate::third_party::llvm_libc::src::src::__support::math::exp10_double_eval::exp10;
use crate::third_party::llvm_libc::src::src::__support::math::exp2_double_eval::exp2;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::{Sign, op_eq};

pub static LOG2_R_DD: rt::Const<[NumberPair_f64; 128]> = rt::Const::new([
    NumberPair_f64 { lo: 0.0, hi: 0.0 },
    NumberPair_f64 { lo: -6.254830526910912e-14, hi: 0.011315313227896695 },
    NumberPair_f64 { lo: -1.800011104506994e-13, hi: 0.02272007650026353 },
    NumberPair_f64 { lo: 1.9001578577058478e-13, hi: 0.03421571533772294 },
    NumberPair_f64 { lo: 1.5779993136598194e-13, hi: 0.04580368961296699 },
    NumberPair_f64 { lo: -3.5540897118851326e-14, hi: 0.057485494660795666 },
    NumberPair_f64 { lo: -1.5413989669708554e-13, hi: 0.06926266243726786 },
    NumberPair_f64 { lo: 1.688656831171635e-13, hi: 0.08113676272523662 },
    NumberPair_f64 { lo: 2.1067041511468125e-13, hi: 0.0931094043912708 },
    NumberPair_f64 { lo: 1.9820158383567929e-13, hi: 0.09913319201905324 },
    NumberPair_f64 { lo: -5.055710049459474e-14, hi: 0.11125675110179145 },
    NumberPair_f64 { lo: 6.1796553011538e-14, hi: 0.12348305343493848 },
    NumberPair_f64 { lo: 4.466345291637466e-14, hi: 0.1296352804165508 },
    NumberPair_f64 { lo: -8.107893466726174e-14, hi: 0.14201900487250896 },
    NumberPair_f64 { lo: 2.1540076490761722e-13, hi: 0.15450994905540938 },
    NumberPair_f64 { lo: 2.2173177502850943e-13, hi: 0.16079621190283433 },
    NumberPair_f64 { lo: -2.2175549631774443e-14, hi: 0.1734515127091072 },
    NumberPair_f64 { lo: 2.2395259483288439e-13, hi: 0.17982103758458834 },
    NumberPair_f64 { lo: -1.9917399279874596e-14, hi: 0.1926450779424158 },
    NumberPair_f64 { lo: -8.867292226211853e-15, hi: 0.19910010007970413 },
    NumberPair_f64 { lo: 1.3693352753699103e-13, hi: 0.2120974406084315 },
    NumberPair_f64 { lo: -7.960223862778872e-14, hi: 0.21864028647542 },
    NumberPair_f64 { lo: 1.2961666388058281e-14, hi: 0.23181567522306068 },
    NumberPair_f64 { lo: 1.3788253208610732e-13, hi: 0.2384487675553828 },
    NumberPair_f64 { lo: 2.5999522490362272e-14, hi: 0.2518071504105137 },
    NumberPair_f64 { lo: -8.216080457578053e-14, hi: 0.2585330135989352 },
    NumberPair_f64 { lo: -2.0825307466611057e-13, hi: 0.2720795454370091 },
    NumberPair_f64 { lo: 9.993174348495601e-14, hi: 0.27890081129271493 },
    NumberPair_f64 { lo: 1.9075301583480665e-13, hi: 0.2857544823336866 },
    NumberPair_f64 { lo: 2.0474716408719944e-13, hi: 0.2995602818587031 },
    NumberPair_f64 { lo: -8.021541520069169e-15, hi: 0.3065130425006828 },
    NumberPair_f64 { lo: 1.795539440320528e-13, hi: 0.31349947281660206 },
    NumberPair_f64 { lo: 7.951818330761124e-14, hi: 0.3275746580284249 },
    NumberPair_f64 { lo: -1.0099633394713634e-13, hi: 0.33466408281492477 },
    NumberPair_f64 { lo: 1.9974390575861778e-13, hi: 0.3417885172480055 },
    NumberPair_f64 { lo: 3.505076895264565e-14, hi: 0.34894830882103633 },
    NumberPair_f64 { lo: 1.266771905137232e-13, hi: 0.3561438102251486 },
    NumberPair_f64 { lo: 1.51722805830989e-13, hi: 0.37064337992023866 },
    NumberPair_f64 { lo: -2.4888447947828258e-15, hi: 0.3779481805436262 },
    NumberPair_f64 { lo: -3.983479855974919e-14, hi: 0.3852901558848316 },
    NumberPair_f64 { lo: -3.932977168458341e-14, hi: 0.39266968625042864 },
    NumberPair_f64 { lo: 9.517021710768741e-14, hi: 0.40008715781277715 },
    NumberPair_f64 { lo: 1.4733181985781966e-13, hi: 0.4150374992786965 },
    NumberPair_f64 { lo: 1.1457264392708988e-13, hi: 0.42257117196413674 },
    NumberPair_f64 { lo: -2.2115992102168893e-13, hi: 0.4301443916692733 },
    NumberPair_f64 { lo: -3.2669290592879725e-14, hi: 0.43775757577896 },
    NumberPair_f64 { lo: -1.5420422453235895e-15, hi: 0.44541114832236417 },
    NumberPair_f64 { lo: -2.1075447043485873e-13, hi: 0.4531055401125741 },
    NumberPair_f64 { lo: -1.4961559966266254e-13, hi: 0.4608411888921182 },
    NumberPair_f64 { lo: 2.0134106501930766e-13, hi: 0.46861853948348653 },
    NumberPair_f64 { lo: 1.520621696507556e-13, hi: 0.47643804394283507 },
    NumberPair_f64 { lo: -6.808076839265879e-15, hi: 0.48430016171596435 },
    NumberPair_f64 { lo: 1.8482976480732484e-13, hi: 0.4922053598011189 },
    NumberPair_f64 { lo: 5.621848729602859e-15, hi: 0.500154112916789 },
    NumberPair_f64 { lo: -9.67451159139632e-14, hi: 0.508146903670422 },
    NumberPair_f64 { lo: -3.022519674058776e-14, hi: 0.5161842227357738 },
    NumberPair_f64 { lo: 1.5887024360595407e-13, hi: 0.5242665690334434 },
    NumberPair_f64 { lo: 1.3787262762541966e-13, hi: 0.5323944499168647 },
    NumberPair_f64 { lo: -1.4294083388465032e-13, hi: 0.5405683813628457 },
    NumberPair_f64 { lo: 1.0675979123384859e-13, hi: 0.5487888881675644 },
    NumberPair_f64 { lo: 6.625288519055792e-14, hi: 0.5570565041512054 },
    NumberPair_f64 { lo: 2.2467200272307296e-13, hi: 0.5653717723630507 },
    NumberPair_f64 { lo: -3.733907276649932e-14, hi: 0.5737352452979394 },
    NumberPair_f64 { lo: 1.0165123437088802e-14, hi: 0.582147485114092 },
    NumberPair_f64 { lo: -4.475041293346832e-15, hi: 0.5906090638623027 },
    NumberPair_f64 { lo: -4.475041293346832e-15, hi: 0.5906090638623027 },
    NumberPair_f64 { lo: -4.525302271206522e-14, hi: 0.5991205637178609 },
    NumberPair_f64 { lo: 1.2741442057794507e-13, hi: 0.6076825772211123 },
    NumberPair_f64 { lo: 1.9686233709301554e-13, hi: 0.6162957075257509 },
    NumberPair_f64 { lo: 5.216949214960851e-14, hi: 0.6249605686530231 },
    NumberPair_f64 { lo: 6.772958123003094e-14, hi: 0.6336777857541165 },
    NumberPair_f64 { lo: 6.772958123003094e-14, hi: 0.6336777857541165 },
    NumberPair_f64 { lo: -1.82872716976671e-13, hi: 0.6424479953820992 },
    NumberPair_f64 { lo: 6.178973681288121e-14, hi: 0.6512718457688607 },
    NumberPair_f64 { lo: 1.3457992854481453e-13, hi: 0.6601499971152407 },
    NumberPair_f64 { lo: 1.3214477037088102e-13, hi: 0.6690831218852509 },
    NumberPair_f64 { lo: 6.33385952568616e-14, hi: 0.6780719051125743 },
    NumberPair_f64 { lo: 6.33385952568616e-14, hi: 0.6780719051125743 },
    NumberPair_f64 { lo: -6.092125480829092e-14, hi: 0.6871170447157056 },
    NumberPair_f64 { lo: -1.978889203524144e-13, hi: 0.696219251823095 },
    NumberPair_f64 { lo: 7.552659103942709e-14, hi: 0.7053792511082975 },
    NumberPair_f64 { lo: 7.552659103942709e-14, hi: 0.7053792511082975 },
    NumberPair_f64 { lo: -1.02668366941445e-13, hi: 0.7145977811378543 },
    NumberPair_f64 { lo: 2.2113852662284353e-13, hi: 0.7238755947255413 },
    NumberPair_f64 { lo: -1.6285823316452491e-13, hi: 0.7332134593052615 },
    NumberPair_f64 { lo: -1.6285823316452491e-13, hi: 0.7332134593052615 },
    NumberPair_f64 { lo: 2.268500031654309e-13, hi: 0.7426121573071214 },
    NumberPair_f64 { lo: 1.7024883460791358e-13, hi: 0.7520724865562443 },
    NumberPair_f64 { lo: 1.7024883460791358e-13, hi: 0.7520724865562443 },
    NumberPair_f64 { lo: 1.5418831696700357e-13, hi: 0.7615952606747669 },
    NumberPair_f64 { lo: -1.8073834051492126e-13, hi: 0.7711813095042999 },
    NumberPair_f64 { lo: -1.8073834051492126e-13, hi: 0.7711813095042999 },
    NumberPair_f64 { lo: -9.898341743527119e-14, hi: 0.7808314795379374 },
    NumberPair_f64 { lo: 1.3800246976244608e-13, hi: 0.7905466343709122 },
    NumberPair_f64 { lo: 1.3800246976244608e-13, hi: 0.7905466343709122 },
    NumberPair_f64 { lo: 1.0749702129807047e-13, hi: 0.8003276551635281 },
    NumberPair_f64 { lo: -2.6284293846288795e-14, hi: 0.810175441120009 },
    NumberPair_f64 { lo: -2.6284293846288795e-14, hi: 0.810175441120009 },
    NumberPair_f64 { lo: -1.7740339410400144e-14, hi: 0.8200909099850833 },
    NumberPair_f64 { lo: -1.600837111708248e-13, hi: 0.8300749985578477 },
    NumberPair_f64 { lo: -1.600837111708248e-13, hi: 0.8300749985578477 },
    NumberPair_f64 { lo: 6.180633020254915e-14, hi: 0.8401286632215488 },
    NumberPair_f64 { lo: 1.2717265173764345e-13, hi: 0.8502528804951908 },
    NumberPair_f64 { lo: 1.2717265173764345e-13, hi: 0.8502528804951908 },
    NumberPair_f64 { lo: 1.4578977761249608e-13, hi: 0.8604486476010607 },
    NumberPair_f64 { lo: 1.4578977761249608e-13, hi: 0.8604486476010607 },
    NumberPair_f64 { lo: 4.3421195976986995e-14, hi: 0.8707169830549901 },
    NumberPair_f64 { lo: -1.3392221040118138e-13, hi: 0.8810589272766265 },
    NumberPair_f64 { lo: -1.3392221040118138e-13, hi: 0.8810589272766265 },
    NumberPair_f64 { lo: -1.5535336137788884e-13, hi: 0.8914755432219863 },
    NumberPair_f64 { lo: -1.5535336137788884e-13, hi: 0.8914755432219863 },
    NumberPair_f64 { lo: -1.8244685526246436e-13, hi: 0.9019679170396557 },
    NumberPair_f64 { lo: -6.781363655020842e-14, hi: 0.9125371587497284 },
    NumberPair_f64 { lo: -6.781363655020842e-14, hi: 0.9125371587497284 },
    NumberPair_f64 { lo: 5.058670394385646e-14, hi: 0.9231844029491185 },
    NumberPair_f64 { lo: 5.058670394385646e-14, hi: 0.9231844029491185 },
    NumberPair_f64 { lo: -1.1228105090517402e-13, hi: 0.9339108095423398 },
    NumberPair_f64 { lo: -1.1228105090517402e-13, hi: 0.9339108095423398 },
    NumberPair_f64 { lo: 1.5033143532803899e-13, hi: 0.9447175644986601 },
    NumberPair_f64 { lo: 1.5033143532803899e-13, hi: 0.9447175644986601 },
    NumberPair_f64 { lo: 4.390985973169353e-15, hi: 0.9556058806415422 },
    NumberPair_f64 { lo: 4.390985973169353e-15, hi: 0.9556058806415422 },
    NumberPair_f64 { lo: -9.250189332390738e-14, hi: 0.9665769984626422 },
    NumberPair_f64 { lo: -9.250189332390738e-14, hi: 0.9665769984626422 },
    NumberPair_f64 { lo: -1.8666159154240307e-13, hi: 0.9776321869717322 },
    NumberPair_f64 { lo: -1.8666159154240307e-13, hi: 0.9776321869717322 },
    NumberPair_f64 { lo: 1.0999274709132034e-13, hi: 0.9887727445766359 },
    NumberPair_f64 { lo: 0.0, hi: 1.0 },
]);

// Rounding tests for 2^hi * (mid + lo) when the output might be denormal.  We
// assume further that
//   1 <= mid < 2,
//   mid + lo < 2,
//   and |lo| << mid.
//
// Notice that, if 0 < x < 2^-1022:
//   double( 2^-1022 + x ) -  2^-1022 = double(x),
// and if -2^-1022 < x < 0:
//   double(-2^-1022 + x ) - -2^-1022 = double(x).
//
// So if we scale |x| up by 2^1022, we can use the "+1 trick" (or "-1 trick"
// when x < 0):
//   double( 1.0 + 2^1022 * x) -  1.0, for x > 0, and
//   double(-1.0 + 2^1022 * x) - -1.0, for x < 0,
// to test how x is rounded in the denormal range.  By adding +-1.0, the
// results will have similar rounding points as denormal outputs, aligning the
// least significant bit of the mantissa with 2^-52 * 2^-1022 = 2^-1074.
//
// Finally, subtracting 1023 in the exponent field converts the rounded normal
// value into the subnormal value.
#[inline]
pub unsafe fn ziv_test_denorm_0(hi: i32, mid: f64, lo: f64, mut err: f64, is_neg: bool) -> optional_f64 {
    let scale_u: usize = (hi.wrapping_add(2045) as usize).wrapping_shl(FPLayout_2::FRACTION_LEN as u32);
    let exp_scale = bit_cast_f64_usize(&raw const scale_u);
    let mid_hi: f64 = mid * exp_scale;
    let lo_scaled: f64 = lo * exp_scale;
    let mut extra_factor: f64 = 0.0;
    let mut scale_down: usize = 0x3FE0_0000_0000_0000;
    // Result is denormal if |mid_hi + lo_scaled| < 1.0.
    // In that case, add +-1.0 to mimic denormal rounding points.
    if is_neg {
        if -1.0 - mid_hi < lo_scaled {
            // Extra rounding step is needed, which adds more rounding errors.
            extra_factor = -1.0;
            scale_down = 0x3FF0_0000_0000_0000;
            err += 2.220446049250313e-16;
        }
    } else if 1.0 - mid_hi > lo_scaled {
        // Extra rounding step is needed, which adds more rounding errors.
        extra_factor = 1.0;
        scale_down = 0x3FF0_0000_0000_0000;
        err += 2.220446049250313e-16;
    }
    // By adding +-1.0, the hardware adder performs rounding at the exact same
    // bit position as denormal rounding.
    let err_scaled: f64 = err * exp_scale;
    let lo_u: f64 = lo_scaled + err_scaled;
    let lo_l: f64 = lo_scaled - err_scaled;
    let upper: f64 = extra_factor + (mid_hi + lo_u);
    let lower: f64 = extra_factor + (mid_hi + lo_l);
    if expects_bool_condition_bool(upper == lower) {
        return optional_f64::cpp_new_f64_ref_246da(&mut bit_cast_f64_usize(
            &bit_cast_usize_f64(&raw const upper).wrapping_sub(scale_down),
        ));
    }
    optional_f64::new_nullopt_t(nullopt)
}

// Upper bound for y = 1075 / |log2(1 - 2^(-53)|, generated by Sollya:
// > y = round(-1075 / log2(1 - 2^(-53)), D, RU);
// > y;
// 0x1.74910d52d3052p62
// > printdouble(y);
// 0x43d74910d52d3052
pub const Y_UPPER_BOUND: usize = 0x43d7_4910_d52d_3052;

// Lower bound for y = 2^(-54) / 1074), generated by Sollya:
// > y = round(2^(-54) / 1074), D, RD);
// > y;
// 0x1.e829f39aef509p-65
// > printdouble(y);
// 0x3bee829f39ae'f509
pub const Y_LOWER_BOUND: usize = 0x3bee_829f_39ae_f509;

#[inline(always)]
pub unsafe fn check_special_inputs(mut x: f64, mut y: f64) -> optional_f64 {
    let xbits = FPBits_f64::new_f64_0(x);
    let ybits = FPBits_f64::new_f64_0(y);
    let x_sign = op_eq(xbits.base.base.base.sign(), Sign::NEG);
    let y_sign = op_eq(ybits.base.base.base.sign(), Sign::NEG);
    let x_abs: FPBits_f64 = xbits.base.abs();
    let y_abs: FPBits_f64 = ybits.base.abs();
    let x_u: usize = xbits.base.uintval();
    let y_u: usize = ybits.base.uintval();
    let y_a: usize = y_abs.base.uintval();
    if expects_bool_condition_bool((x_u & 0x0003_FFFF_FFFF_FFFF) == 0) || (y_u & 0x000F_FFFF_FFFF_FFFF) == 0 {
        // If x or y is signaling NaN
        if x_abs.base.base.is_signaling_nan() || y_abs.base.base.is_signaling_nan() {
            raise_except_if_required(1);
            return optional_f64::cpp_new_f64_ref_246da(&mut FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(
                Sign::POS,
                0,
            )));
        }
        if x == 1.0 || y == 0.0 {
            return optional_f64::cpp_new_f64_ref_246da(&mut 1.0);
        }
        if x == 0.0 {
            if y_abs.base.base.is_nan() {
                return optional_f64::cpp_new_f64_ref_246da(&raw mut y);
            }
            if y_abs.base.base.is_inf() {
                return optional_f64::cpp_new_f64_ref_246da(&mut if y_sign {
                    FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::POS))
                } else {
                    0.0
                });
            }
            let out_is_neg: bool = x_sign && is_odd_integer_f64(y);
            if y_sign {
                // pow(0, negative number) = inf
                set_errno_if_required(33);
                raise_except_if_required(4);
                return optional_f64::cpp_new_f64_ref_246da(&mut FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(
                    if out_is_neg { Sign::NEG } else { Sign::POS },
                )));
            }
            // pow(0, positive number) = 0
            return optional_f64::cpp_new_f64_ref_246da(&mut if out_is_neg { -0.0 } else { 0.0 });
        }
        if y == 1.0 {
            return optional_f64::cpp_new_f64_ref_246da(&raw mut x);
        }
        if y == 2.0 {
            return optional_f64::cpp_new_f64_ref_246da(&mut (x * x));
        }
        if y == 0.5 && !x_sign {
            return optional_f64::cpp_new_f64_ref_246da(&mut sqrt_f64_f64(x));
        }
        if x == 2.0 {
            return optional_f64::cpp_new_f64_ref_246da(&mut exp2(y));
        }
        if x == 10.0 {
            return optional_f64::cpp_new_f64_ref_246da(&mut exp10(y));
        }
        // For x = 2^(+- 2^n):
        //   x^y = 2^(+- 2^n * y).
        if !x_sign
            && x_abs.base.base.is_normal()
            && xbits.base.get_mantissa() == 0
            && y_a > Y_LOWER_BOUND
            && y_a < Y_UPPER_BOUND
        {
            let e_x: i32 = xbits.base.get_exponent();
            let abs_e = if e_x > 0 { e_x } else { e_x.wrapping_neg() } as u32;
            if has_single_bit_u32(abs_e) {
                let hi: f64 = e_x as f64 * y;
                if hi >= 1024.0 {
                    return optional_f64::cpp_new_f64_ref_246da(&mut set_overflow_f64(Sign::POS));
                }
                if hi < -1075.0 {
                    return optional_f64::cpp_new_f64_ref_246da(&mut set_underflow_f64(Sign::POS));
                }
                if hi >= -1022.0 {
                    return optional_f64::cpp_new_f64_ref_246da(&mut exp2(hi));
                }
            }
        }
    }
    optional_f64::new_nullopt_t(nullopt)
}

#[inline(always)]
pub unsafe fn check_exceptional_cases(
    x: *mut f64,
    y: *mut f64,
    e_x: *mut f64,
    x_mant: *mut usize,
    is_neg: *mut bool,
    sign_d: *mut f64,
) -> optional_f64 {
    let xbits = FPBits_f64::new_f64_0(*x);
    let ybits = FPBits_f64::new_f64_0(*y);
    let x_sign = op_eq(xbits.base.base.base.sign(), Sign::NEG);
    let y_sign = op_eq(ybits.base.base.base.sign(), Sign::NEG);
    let x_abs: FPBits_f64 = xbits.base.abs();
    let y_abs: FPBits_f64 = ybits.base.abs();
    let y_mant: usize = ybits.base.get_mantissa();
    let x_a: usize = x_abs.base.uintval();
    let y_a: usize = y_abs.base.uintval();
    // If x or y is signaling NaN
    if x_abs.base.base.is_signaling_nan() || y_abs.base.base.is_signaling_nan() {
        raise_except_if_required(1);
        return optional_f64::cpp_new_f64_ref_246da(&mut FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(
            Sign::POS,
            0,
        )));
    }
    // |y| > |1075 / log2(1 - 2^-53)|.
    if y_a > Y_UPPER_BOUND {
        if y_a >= FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
            // y is inf or nan
            if y_mant != 0 {
                // y is NaN
                // pow(1, NaN) = 1 is already dealt with.
                // pow(x, NaN) = NaN
                return optional_f64::cpp_new_f64_ref_52aad(y);
            }
            // Now y is +-Inf
            if x_abs.base.base.is_nan() {
                // pow(NaN, +-Inf) = NaN
                return optional_f64::cpp_new_f64_ref_52aad(x);
            }
            if x_a == FPRepSem_2_FPBits_f64::one(Sign::POS).base.uintval() {
                // pow(+-1, +-Inf) = 1.0
                return optional_f64::cpp_new_f64_ref_246da(&mut 1.0);
            }
            // pow (|x| < 1, -inf) = +inf
            // pow (|x| < 1, +inf) = 0.0
            // pow (|x| > 1, -inf) = 0.0
            // pow (|x| > 1, +inf) = +inf
            return optional_f64::cpp_new_f64_ref_246da(&mut if (x_a
                < FPRepSem_2_FPBits_f64::one(Sign::POS).base.uintval())
                == y_sign
            {
                FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::POS))
            } else {
                0.0
            });
        }
        // x^y will overflow / underflow in double precision.  Set y to a
        // large enough exponent but not too large, so that the computations
        // won't overflow in double precision.
        *y = if y_sign { -1.2676506002282294e30 } else { 1.2676506002282294e30 };
    }
    // y is finite and non-zero.
    if x_a > FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
        // x is NaN.
        // pow (aNaN, 0) is already taken care above.
        return optional_f64::cpp_new_f64_ref_52aad(x);
    }
    if x_sign {
        if is_integer_f64(*y) {
            *x = -*x;
            if is_odd_integer_f64(*y) {
                *is_neg = true;
                *sign_d = -1.0;
            }
        } else if *x != 0.0 && x_a < FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
            // pow( negative, non-integer ) = NaN
            set_errno_if_required(33);
            raise_except_if_required(1);
            return optional_f64::cpp_new_f64_ref_246da(&mut FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(
                Sign::POS,
                0,
            )));
        }
    }
    if x_a == FPRepSem_2_FPBits_f64::inf(Sign::POS).base.uintval() {
        if y_sign {
            return optional_f64::cpp_new_f64_ref_246da(&mut if *is_neg { -0.0 } else { 0.0 });
        }
        return optional_f64::cpp_new_f64_ref_246da(&mut if *is_neg {
            -FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::POS))
        } else {
            FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::POS))
        });
    }
    if y_a <= Y_LOWER_BOUND {
        return optional_f64::cpp_new_f64_ref_246da(&mut 1.0);
    }
    // Normalize denormal inputs.
    if x_a < FPRepSem_2_FPBits_f64::min_normal(Sign::POS).base.uintval() {
        let x_norm = FPBits_f64::new_f64_0(*x * 1.8446744073709552e19);
        *e_x = x_norm.base.get_exponent() as f64 - 64.0;
        *x_mant = x_norm.base.get_mantissa();
    }
    optional_f64::new_nullopt_t(nullopt)
}

#[inline]
pub unsafe fn is_exact_rounding_boundary(x: f64, y: f64, exact_m: *mut usize, exact_exp: *mut i32) -> bool {
    let xbits = FPBits_f64::new_f64_0(x);
    let mut x_e: i32 = 0;
    let mut x_mant: usize = xbits.base.get_mantissa();
    if expects_bool_condition_bool(xbits.base.get_biased_exponent() == 0) {
        if x_mant != 0 {
            let shift: i32 = countl_zero_usize(x_mant).wrapping_sub(11);
            x_mant = x_mant.wrapping_shl(shift as u32) & FPStorage_2::FRACTION_MASK;
            x_e = (-1022i32).wrapping_sub(shift);
        }
    } else {
        x_e = xbits.base.get_exponent();
    }
    // Case 1: x = 2^e.
    if x_mant == 0 {
        let e = x_e as f64;
        let ey: f64 = e * y;
        if is_integer_f64(ey) {
            *exact_m = 1;
            *exact_exp = rt::f64_to_i32(ey);
            return true;
        }
        return false;
    }
    // Case 2: x is not a power of 2.
    if y < 0.0 || y > 35.0 {
        return false;
    }
    // Decompose y = n * 2^f with n odd.
    let ybits = FPBits_f64::new_f64_0(y);
    let y_mant = (ybits.base.get_mantissa() as u64 | (1 << FPLayout_2::FRACTION_LEN)) as usize;
    let y_exp: i32 = ybits.base.get_exponent().wrapping_sub(FPLayout_2::FRACTION_LEN);
    let tz_y = countr_zero_usize(y_mant);
    let n: usize = y_mant.wrapping_shr(tz_y as u32);
    let f: i32 = y_exp.wrapping_add(tz_y);
    if n > 35 || f < -5 {
        return false;
    }
    // Decompose x = m * 2^e with m odd.
    let full_x_mant = (x_mant as u64 | (1 << FPLayout_2::FRACTION_LEN)) as usize;
    let tz_x = countr_zero_usize(full_x_mant);
    let m: usize = full_x_mant.wrapping_shr(tz_x as u32);
    let e: i32 = x_e.wrapping_sub(FPLayout_2::FRACTION_LEN).wrapping_add(tz_x);
    if f < 0 {
        // Non-integer exponent: y = n / 2^(-f) with -f in {1, ..., 5}.
        let ey: f64 = e as f64 * y;
        if !is_integer_f64(ey) {
            return false;
        }
        // Check if m^(2^f) is an integer by taking repeated square roots -f times.
        let count: i32 = f.wrapping_neg();
        let mut cur = m;
        for _ in 0..count {
            let s: usize = rt::f64_to_usize(sqrt_f64_f64(cur as f64));
            if s.wrapping_mul(s) != cur {
                return false;
            }
            cur = s;
        }
        // Compute res = cur^n and ensure res <= 2^54.
        let mut res: usize = 1;
        for _ in 0..n {
            if res as u64 > rt::div(1u64 << 54, cur as u64) {
                return false;
            }
            res = res.wrapping_mul(cur);
        }
        *exact_m = res;
        *exact_exp = rt::f64_to_i32(ey);
        true
    } else {
        // Integer exponent: f >= 0, so y is an integer.
        let y_int: i32 = rt::f64_to_i32(y);
        let mut res: usize = 1;
        for _ in 0..y_int {
            if res as u64 > rt::div(1u64 << 54, m as u64) {
                return false;
            }
            res = res.wrapping_mul(m);
        }
        *exact_m = res;
        *exact_exp = e.wrapping_mul(y_int);
        true
    }
}

//===-- Collection of utils for asin/acos -----------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/asin_utils.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_with_a_dyadic_float_dyadic_float_dyadic_float;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::x86_64::nearest_integer::nearest_integer;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub const PI: NumberPair = NumberPair { lo: 1.2246467991473532e-16, hi: 3.141592653589793 };

pub const PI_OVER_TWO: NumberPair = NumberPair { lo: 6.123233995736766e-17, hi: 1.5707963267948966 };

// The Taylor expansion of asin(x) around 0 is:
//   asin(x) = x + x^3/6 + 3x^5/40 + ...
//           ~ x * P(x^2).
// Let u = x^2, then P(x^2) = P(u), and |x| = sqrt(u).  Note that when
// |x| <= 0.5, we have |u| <= 0.25.
// We approximate P(u) by breaking it down by performing range reduction mod
//   2^-5 = 1/32.
// So for:
//   k = round(u * 32),
//   y = u - k/32,
// we have that:
//   x = sqrt(u) = sqrt(k/32 + y),
//   |y| <= 2^-5 = 1/32,
// and:
//   P(u) = P(k/32 + y) = Q_k(y).
// Hence :
//   asin(x) = sqrt(k/32 + y) * Q_k(y),
// Or equivalently:
//   Q_k(y) = asin(sqrt(k/32 + y)) / sqrt(k/32 + y).
// We generate the coefficients of Q_k by Sollya as following:
// > procedure ASIN_APPROX(N, Deg) {
//     abs_error = 0;
//     rel_error = 0;
//     deg = [||];
//     for i from 2 to Deg do deg = deg :. i;
//     for i from 1 to N/4 do {
//       F = asin(sqrt(i/N + x))/sqrt(i/N + x);
//       T = taylor(F, 1, 0);
//       T_DD = roundcoefficients(T, [|DD...|]);
//       I = [-1/(2*N), 1/(2*N)];
//       Q = fpminimax(F, deg, [|D...|], I, T_DD);
//       abs_err = dirtyinfnorm(F - Q, I);
//       rel_err = dirtyinfnorm((F - Q)/x^2, I);
//       if (abs_err > abs_error) then abs_error = abs_err;
//       if (rel_err > rel_error) then rel_error = rel_err;
//       d0 = D(coeff(Q, 0));
//       d1 = coeff(Q, 0) - d0;
//       write("{", d0, ", ", d1);
//       d0 = D(coeff(Q, 1)); d1 = coeff(Q, 1) - d0;  write(", ", d0, ", ", d1);
//       for j from 2 to Deg do {
//         write(", ", coeff(Q, j));
//       };
//       print("},");
//     };
//     print("Absolute Errors:", D(abs_error));
//     print("Relative Errors:", D(rel_error));
//  };
// > ASIN_APPROX(32, 9);
// Absolute Errors: 0x1.69837b5183654p-72
// Relative Errors: 0x1.4d7f82835bf64p-55

// For k = 0, we use the degree-18 Taylor polynomial of asin(x)/x:
//
// > P = 1 + x^2 * DD(1/6) + x^4 * D(3/40) + x^6 * D(5/112) + x^8 * D(35/1152) +
//       x^10 * D(63/2816) + x^12 * D(231/13312) + x^14 * D(143/10240) +
//       x^16 * D(6435/557056) + x^18 * D(12155/1245184);
// > dirtyinfnorm(asin(x)/x - P, [-1/64, 1/64]);
// 0x1.999075402cafp-83

pub static ASIN_COEFFS: rt::Const<[[f64; 12]; 9]> = rt::Const::new([
    [
        1.0,
        0.0,
        0.16666666666666666,
        9.25185853854297e-18,
        0.075,
        0.044642857142857144,
        0.030381944444444444,
        0.022372159090909092,
        0.017352764423076924,
        0.01396484375,
        0.011551800896139705,
        0.009761609529194078,
    ],
    [
        1.0052829675705146,
        -5.363981194877168e-17,
        0.1714887748961512,
        -9.485927376313928e-18,
        0.07937037178898687,
        0.048670155801613976,
        0.03414751078571282,
        0.025933171963669736,
        0.020750253528450818,
        0.017229164059261705,
        0.014711192942172657,
        0.012829619931034835,
    ],
    [
        1.0107210205683146,
        2.633607878967623e-17,
        0.17659630736263912,
        -1.0922119613857587e-17,
        0.08414150415743894,
        0.05320511390567173,
        0.03852296265740007,
        0.030203940548372835,
        0.02495655180763238,
        0.021401630434968323,
        0.018879195174140544,
        0.017007236573701127,
    ],
    [
        1.016323485964662,
        -4.943036930497581e-17,
        0.1820158768699657,
        4.396955629435759e-18,
        0.08936479249264097,
        0.058331424100435715,
        0.04363208895681353,
        0.03535660778445227,
        0.030201007653870078,
        0.026778347318565494,
        0.024427898646239968,
        0.022757175952810765,
    ],
    [
        1.0221005752492498,
        -2.632985627554085e-17,
        0.18777756960179107,
        -1.0767284600247975e-18,
        0.09510025970319365,
        0.06415008425334139,
        0.049629278518193744,
        0.04161308930391703,
        0.036789251861472055,
        0.03376724574214545,
        0.031888169903197164,
        0.030760480277473308,
    ],
    [
        1.0280635019574904,
        -6.544150189403774e-17,
        0.19391553902766195,
        1.330358077817241e-17,
        0.10141837423511324,
        0.07078375908259048,
        0.05670854543647092,
        0.04926196929185516,
        0.04513261206532153,
        0.042936558168103205,
        0.04203376598832723,
        0.04203514622651881,
    ],
    [
        1.034224619675018,
        2.3661883234451118e-17,
        0.20046872740117394,
        -1.3286936531206967e-17,
        0.10840233548285975,
        0.07838245465997358,
        0.06511568263482359,
        0.058682052259422475,
        0.055790570129675816,
        0.055087241972039985,
        0.05598451349712352,
        0.05811613007077158,
    ],
    [
        1.0405975850063638,
        4.0405187993459635e-17,
        0.2074817483248279,
        -2.6745529495805818e-18,
        0.1161509702406182,
        0.08713097064726283,
        0.07516480323451653,
        0.07037558633807281,
        0.06953282930238269,
        0.07136274253496179,
        0.07539793022362404,
        0.08137359168191986,
    ],
    [
        1.0471975511965979,
        -1.072081766451091e-16,
        0.21500597436530758,
        -1.2605006755532307e-17,
        0.12478243582357829,
        0.09725878653440617,
        0.08726111319734217,
        0.0850157341592567,
        0.08743136651539486,
        0.0934179941961386,
        0.10277197387338934,
        0.11550150834741524,
    ],
]);

/// We calculate the lower part of the approximation P(u).
#[inline]
pub unsafe fn asin_eval_f64(u: *const NumberPair, idx: *mut u32, err: *mut f64) -> NumberPair {
    // k = round(u * 32).
    let k = nearest_integer((*u).hi * 32.0);
    *idx = rt::f64_to_u32(k);
    // y = u - k/32.
    let y_hi = multiply_add(k, -0.03125, (*u).hi); // Exact
    let y = exact_add_fast2_sum(y_hi, (*u).lo);
    let y2 = y.hi * y.hi;
    // Add double-double errors in addition to the relative errors from y2.
    *err = multiply_add(*err, y2, 1.9721522630525295e-31);
    let c0 = quick_mult_number_pair(
        y,
        NumberPair {
            lo: (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[3],
            hi: (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[2],
        },
    );
    let c1 = multiply_add(
        y.hi,
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[5],
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[4],
    );
    let c2 = multiply_add(
        y.hi,
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[7],
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[6],
    );
    let c3 = multiply_add(
        y.hi,
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[9],
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[8],
    );
    let c4 = multiply_add(
        y.hi,
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[11],
        (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[10],
    );
    let y4 = y2 * y2;
    let d0 = multiply_add(y2, c2, c1);
    let d1 = multiply_add(y2, c4, c3);
    let mut r = exact_add_fast2_sum((*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[0], c0.hi);
    let e1 = multiply_add(y4, d1, d0);
    r.lo = multiply_add(y2, e1, (*(ASIN_COEFFS.p() as *const [f64; 12]).offset(*idx as isize))[1] + c0.lo + r.lo);
    r
}

// Follow the discussion above, we generate the coefficients of Q_k by Sollya as
// following:
// > procedure PRINTF128(a) {
//   write("{");
//   if (a < 0)
//     then write("Sign::NEG, ") else write("Sign::POS, ");
//   a_exp = floor(log2(a)) + 1;
//   write((a + 2 ^ a_exp) * 2 ^ -128);
//   print("},");
// };
// > verbosity = 0;
// > procedure ASIN_APPROX(N, Deg) {
//     abs_error = 0;
//     rel_error = 0;
//     for i from 1 to N / 4 do {
//       Q = fpminimax(asin(sqrt(i / N + x)) / sqrt(i / N + x), Deg,
//                     [| 128... | ], [ -1 / (2 * N), 1 / (2 * N) ]);
//       abs_err = dirtyinfnorm(asin(sqrt(i / N + x)) - sqrt(i / N + x) * Q,
//                              [ -1 / (2 * N), 1 / (2 * N) ]);
//       rel_err = dirtyinfnorm(asin(sqrt(i / N + x)) / sqrt(i / N + x) - Q,
//                              [ -1 / (2 * N), 1 / (2 * N) ]);
//       if (abs_err > abs_error) then abs_error = abs_err;
//       if (rel_err > rel_error) then rel_error = rel_err;
//       write("{");
//       for j from 0 to Deg do PRINTF128(coeff(Q, j));
//       print("},");
//     };
//     print("Absolute Errors:", abs_error);
//     print("Relative Errors:", rel_error);
//   };
// > ASIN_APPROX(64, 15);
// ...
// Absolute Errors: 0x1.0b3...p-129
// Relative Errors: 0x1.1db...p-128
//
// For k = 0, we use Taylor polynomial of asin(x)/x around x = 0.
//   asin(x)/x ~ 1 + x^2/6 + (3 x^4)/40 + (5 x^6)/112 + (35 x^8)/1152 +
//               + (63 x^10)/2816 + (231 x^12)/13312 + (143 x^14)/10240 +
//               + (6435 x^16)/557056 + (12155 x^18)/1245184 +
//               + (46189 x^20)/5505024 + (88179 x^22)/12058624 +
//               + (676039 x^24)/104857600 + (1300075 x^26)/226492416 +
//               + (5014575 x^28)/973078528 + (9694845 x^30)/2080374784.

pub static ASIN_COEFFS_F128: rt::Const<[[DyadicFloat<128, 2>; 16]; 17]> = rt::Const::new([
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297829382473034411, 12297829382473034410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11068046444225730970, 11068046444225730969] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7905747460161236407, 13176245766935394011] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10248191152060862009, 17934334516106508515] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8384883669867978007, 13206191780042065361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7094901566811366006, 10243264137083909671] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14757395258967641293, 16486777515877911756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14106333703424951236, 13637959342178419651] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13592337738522827507, 11524474414881763974] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11419412998010674810, 9905560151838849511] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11228452914431900984, 17266213545300128990] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13281655733070877164, 15223044942439613726] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10931403895531586143, 13553280753596522192] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17174554827246823918, 12167908459817567337] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17256631552825064415, 11003452703985563581] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4234431653166383577, 9247561707481526367] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10161518366291258907, 12473214957080355881] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18010349227406119499, 11383560728464174871] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1442526202842937664, 13753214089589818863] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12972321863599287644, 9502354978167057026] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17103978984341832998, 14210262419435085078] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14881060844280312638, 11193409224974097887] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2816298432762523462, 18297521762738572711] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [300700538948673259, 15373081153862987432] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6822648773055483743, 13194829657024366216] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4105073283468739002, 11519794304493621876] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1973160711862908999, 10198231307121993377] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7530297937363304335, 18266626755134555541] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3479176485023048525, 16519842976584445627] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9840595134424114306, 15068679793146177121] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10810355262618786472, 13842448977921817611] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4797230925195681097, 9272098812216270353] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1145571387760562238, 12653638168093152580] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17962452829761607110, 11712999483412938245] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4137797251616670251, 14364894529599090973] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5820265810955684706, 10078566275498010228] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13640212585588252460, 15308242759424629398] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16575942684579535719, 12248788050683143395] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16311051021675646816, 10170303988194522258] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3390008433796997529, 17361863048843341763] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1828785334780179250, 15139768221779429773] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1817893859794032007, 13429264126930494439] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10452426328401662452, 12079070812375646021] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5821272862162919127, 10991204673611301988] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2721780735448161916, 10099659775703317801] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13339743803007171211, 9360660669463775168] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8591063641496016978, 17473996279963912040] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12358384681352764759, 9296993406878983714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9957228490808704819, 12839323101410743124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2628756268549486116, 12057207240583356247] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15915007190653596037, 15013969835321888024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9581282802287818836, 10699670214579473904] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3974329181160094611, 16510622226760595176] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1760758958159943343, 13423019728733704939] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6104500205805401129, 11325149306235045537] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16223643340562852070, 9823185471221162054] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8295721766040693138, 17409958009866120345] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15443125828424882486, 15694061350468579568] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11967762163865856767, 14345989468756248927] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [553581242019017633, 13266711657087905470] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7605809572684699817, 12389432385481552554] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8151737631902537541, 11669335827997630892] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4799222365784887697, 11070331913528917777] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16739547145964690941, 9322255998171113714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1656867421634216817, 13030507545123013850] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7378072456315318346, 12417094345353956453] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4800452516639980481, 15703377914087869355] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9769827691780892744, 11369971729565412212] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9193010559178090626, 17829259561864199170] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2105572971731250168, 14731749391336868879] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5771803065643251789, 12633294321887511803] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16249047452598657580, 11138251461013134873] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3759906798212862971, 10033236846313343471] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10532085181377247236, 18387793831783701624] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12727547733288101978, 17086575914219352513] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8707598706502671384, 16062949394523971120] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11992718561153343741, 15249535399767944188] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [770767712474344976, 14603136754128761935] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1215279453904355199, 14082671115302601167] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [576842817313605872, 9347897571473159389] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6359143933238002378, 13227444066288270801] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15806445513547818575, 12793643270025353302] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5335307644040577581, 16436340825956018331] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9122016654357919056, 12094269022623818729] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16636834132762441393, 9638794165225113947] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11994698655459955220, 16192990211334465259] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14385603653289169913, 14118141295063623756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11424141073973322062, 12655806352022445921] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9952895664550052616, 11591579611364898586] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8266645350817953139, 10800462640623917409] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [189016479669324587, 10205125484710220089] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7737358447380945465, 9755431255274924404] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11306761289929102521, 9417625774857129562] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4784467855041011980, 18340452580138860630] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1295623052993162163, 17986082221199390374] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1573765174919374834, 9373929620845229624] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8080795441084723867, 13430401191888349508] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14835702725201177795, 13187915650495270468] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [530762675100835038, 17216397629372020899] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2097200906299512561, 12877919654105694835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [961072123214329931, 10435428721712159477] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1686712791565474991, 17827530274589764534] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18386075628408687611, 15807148434444258332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8986521495447043061, 14411252552417862299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17372446614638320770, 13424789824096321087] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12958134579732338125, 12722508493392593268] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2799570012748887342, 12227108280956796485] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1465551790955089382, 11888697048923311487] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2505296099546258522, 11673939039292763705] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3827217393810569511, 11562812446062790453] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6007871311308175546, 11533950475284154963] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [799955160938135358, 9400364181445567533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17183866010002266696, 13639664706007358250] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14125559976427178602, 13601060143547551703] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7844886172316586749, 18047441667291724055] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [376005450581968812, 13726916818670142406] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13027946687164592369, 11313206692176998549] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3691854117394935155, 9829708997971925029] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15650331157986009341, 17732619794015282274] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [40596170398412089, 16446948605328479877] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6240667580689709404, 15587361466866693746] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14721601442664773568, 15029068329103288046] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [308992197322098430, 14695584520460105817] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15060570841668056959, 14538131646888331116] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9272655996565995086, 14524756594109724633] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4752232604807909013, 14638020754654068298] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1610297512459731297, 14856679918993564420] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2765902846838201479, 9427213864607110925] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10172690263263474485, 13855539076909688752] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13374666506500594010, 14034321216705014030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13707888724555187554, 9466881492226351639] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16539178527139457252, 14647977590154570154] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14473465222027629284, 12282016135945889373] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15810011630250618873, 10858271485494825582] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7199872166002179764, 9966333289255703090] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10303127717733614170, 9406866182794176230] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13074513278626988168, 18145830099132980905] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13555368807886457021, 17805892007168970982] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10933135226294726410, 17719672176674271039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8311251072381242047, 17841117917001334138] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11848659612226209313, 18141487943225953637] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1691099260695781248, 9304056345236415582] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7454598035661877928, 9611127494224417007] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16246524706908754342, 9454491895840662895] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3703213300008958228, 14078349029575728171] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4313719167567202772, 14489049000171061439] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16227115611989960514, 9940048344250752352] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6359705395805604963, 15648645268698523921] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5219390470177407871, 13353155824676557713] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8140373369764330094, 12015666587612644407] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11934299266285055539, 11226190507484440959] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17162480710234278853, 10786406638633525092] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10314837777679426863, 10590858959940211041] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4617819274204783065, 10579949082797504285] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9957287015056941679, 10718914956527801795] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16738042573252006292, 10987530263296113247] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9499759172171308791, 11374695698522564269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6830092363538251554, 11878717830655454932] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9954782162559447262, 12493032589995857537] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7538840838449788892, 9482212156065711524] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11639886572560903237, 14308441281434866645] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11161517731821690312, 14966710351094661932] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2372755655310456939, 10445839106973288496] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15437758282542737856, 16737408391249517687] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17014870359654617930, 14539567041271215677] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3468860009351645743, 13320797246647479187] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10811352608119334313, 12672637409115063184] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12874847837929359439, 12399066076700387382] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12799552673796219841, 12397635695787053078] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18182357361875469136, 12612462667993826607] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17551090163954157849, 13013247123040541227] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2884071559711621040, 13585046407833199680] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5001773184821085075, 14322969154798495123] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15959792668244486903, 15233619839281613162] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4041209632971342438, 16317129185247880808] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2345408073733455737, 9510389226406996980] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4263268074986028520, 14546186461568641803] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17403313916532435312, 15468901304866263603] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1812662469244250904, 10987153311886484770] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3338099699279152164, 17923839489762134441] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14200443693401948541, 15856108685987241531] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1412399354768349217, 14795762492623127208] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7237057307761463621, 14337524145759022051] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8020942951592360050, 14289657788641700081] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6423487228926374386, 14555112475656658724] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18224714788890020823, 15084597009526624187] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4268362243922570711, 15855744196106755986] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16556854335202662049, 16863081758138275152] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2885277788514717959, 18112976974037946210] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2460842807803522448, 9813376030940799581] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5057843108163878376, 10709054576166219511] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4470608344266476932, 9539038436937326810] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11015088439507210768, 14791981236606802987] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13296373109955433212, 15997361117157745292] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11041079038543751231, 11567208647853407091] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16457926214925878185, 9609378661896961395] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14767797820185221441, 17319884795694408284] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17323915472091858897, 16466472234637300265] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13776239701419914955, 16258887124630770220] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10527390895173906272, 16512694949204500506] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16797408439473089260, 17139949674801845359] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6234038260603133825, 18102517370314151263] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8953897553358578482, 9695792206112717967] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14809219678478615312, 10509034726878099449] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3997660159218607046, 11504058450096930898] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17020201362028488642, 12704336778857982270] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8925253574794565700, 14129648066220529771] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13679661648260382075, 9568175919795773382] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14658912109570035247, 15046250669983660101] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8372203005253577028, 16553988134902229706] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6858692814210637826, 12189582798454097419] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2216980049501996005, 10317208552945176172] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9697574504544841484, 9475317859525129238] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13247068243384522753, 18363395221198543118] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4340426950697584140, 9241151139279262396] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10818666225220979516, 9567367485496899044] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9524514598311993532, 10123761086495293654] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [255094689092296629, 10900408176509174481] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6121063867840813288, 11904160020647402190] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10487100278165008322, 13154303080439936734] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17425387140257604704, 14680872502188236366] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15301621062578411563, 16529517237876373773] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3054791696550376025, 9371606595854033603] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12397707730011573003, 9597818667166306676] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12042494039860126148, 15309450845255663418] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [542709045575121772, 17140857775533910139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9878782616194447317, 12858261731391661038] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2894635930566558033, 11092367108792887005] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4227747259853008115, 10385603441466833383] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10420287692008409503, 10261236190600344906] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13826639607095273390, 10531284486675322359] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4927109527534665866, 11118676081424965018] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16698171641760436603, 11998493185502533916] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9267649331003701786, 13175452479184227110] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9161411460883178632, 14674720350159764525] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3765410090586598302, 16538464575960595177] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2309665604849400145, 9412646582947816043] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7550861721290581635, 10809317902570391686] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15638934088007766715, 12501174918349395165] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2917695295277012830, 9627984594666379514] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7477415227551493633, 15582071788918369194] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12310686819853988136, 17760242943014679595] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13582758977484163715, 13577695587926413189] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1941706948356000601, 11942774065193315091] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12993900284832167824, 11404056246528000868] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17579471617390769702, 11493118198994301621] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3505235151153390865, 12032907078203622593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13607265361946319165, 12960462168747512499] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5256055482866020604, 14268929992004940442] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7962149857194265481, 15986060318825137410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1666829289930052588, 18166338848203548007] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18009769642932618858, 10444616237791832034] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1571279723768708217, 12130399276631959872] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15600132757957139551, 14213670211663440884] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3179343710964511887, 16772828590109841118] } },
        },
    ],
    [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -127,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3303837860846463115, 9658692610769497123] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16872597315780960073, 15864640733741540445] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12891813101811990110, 18414637268253086935] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2367647535548219251, 14352863552957929955] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [801925550056182095, 12877467381704094941] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5595820347504339511, 12546107921784984677] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11902662545465815689, 12902594782708115981] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15863053007824166996, 13786066564714330269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8041666184299398935, 15154739595944441127] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3952417204255343414, 17029305097124523771] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17210569301728637369, 9736628338890306652] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2448353849096285054, 11293713157425820913] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1275130978940881029, 13255684422923596927] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9515534001148395200, 15714533287637277590] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12883973837056353804, 9397906980389660178] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17532866892662886032, 11320293036267571876] } },
        },
    ],
]);

pub static PI_OVER_TWO_F128: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -127,
    mantissa: BigInt::<128, 2> { val: array::<2> { data: [14179128828124470481, 14488038916154245684] } },
});

pub static PI_F128: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -126,
    mantissa: BigInt::<128, 2> { val: array::<2> { data: [14179128828124470481, 14488038916154245684] } },
});

#[inline]
pub unsafe fn asin_eval(u: *const DyadicFloat<128, 2>, idx: u32) -> DyadicFloat<128, 2> {
    polyeval_with_a_dyadic_float_dyadic_float_dyadic_float(
        u,
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[0],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[1],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[2],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[3],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[4],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[5],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[6],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[7],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[8],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[9],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[10],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[11],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[12],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[13],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[14],
        &raw const (*(ASIN_COEFFS_F128.p() as *const [DyadicFloat<128, 2>; 16]).offset(idx as isize))[15],
    )
}

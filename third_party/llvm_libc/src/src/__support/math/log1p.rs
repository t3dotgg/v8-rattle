//===-- Double-precision log1p(x) function --------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log1p.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::CPP::bit::bit_cast;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary32, FPLayoutIEEE754Binary64, FPRepSemIEEE754Binary64, FPStorage, FPType,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_f64_with_f64_with_3_args;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{exact_add_fast2_sum, exact_mult};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{LOG_2_HI, LOG_2_LO};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

/// R1[i] = 2^-8 * nearestint( 2^8 / (1 + i * 2^-7) )
pub static R1: rt::Const<[f64; 129]> = rt::Const::new([
    1.0, 0.9921875, 0.984375, 0.9765625, 0.96875, 0.9609375, 0.95703125, 0.94921875, 0.94140625, 0.93359375,
    0.92578125, 0.921875, 0.9140625, 0.90625, 0.90234375, 0.89453125, 0.890625, 0.8828125, 0.875, 0.87109375,
    0.86328125, 0.859375, 0.8515625, 0.84765625, 0.84375, 0.8359375, 0.83203125, 0.82421875, 0.8203125, 0.81640625,
    0.80859375, 0.8046875, 0.80078125, 0.796875, 0.7890625, 0.78515625, 0.78125, 0.77734375, 0.76953125, 0.765625,
    0.76171875, 0.7578125, 0.75390625, 0.75, 0.74609375, 0.73828125, 0.734375, 0.73046875, 0.7265625, 0.72265625,
    0.71875, 0.71484375, 0.7109375, 0.70703125, 0.703125, 0.69921875, 0.6953125, 0.69140625, 0.6875, 0.68359375,
    0.6796875, 0.67578125, 0.671875, 0.671875, 0.66796875, 0.6640625, 0.66015625, 0.65625, 0.65234375, 0.6484375,
    0.64453125, 0.64453125, 0.640625, 0.63671875, 0.6328125, 0.62890625, 0.62890625, 0.625, 0.62109375, 0.6171875,
    0.6171875, 0.61328125, 0.609375, 0.60546875, 0.60546875, 0.6015625, 0.59765625, 0.59375, 0.59375, 0.58984375,
    0.5859375, 0.5859375, 0.58203125, 0.578125, 0.578125, 0.57421875, 0.5703125, 0.5703125, 0.56640625, 0.5625, 0.5625,
    0.55859375, 0.5546875, 0.5546875, 0.55078125, 0.55078125, 0.546875, 0.54296875, 0.54296875, 0.5390625, 0.5390625,
    0.53515625, 0.53515625, 0.53125, 0.52734375, 0.52734375, 0.5234375, 0.5234375, 0.51953125, 0.51953125, 0.515625,
    0.515625, 0.51171875, 0.51171875, 0.5078125, 0.5078125, 0.50390625, 0.50390625, 0.5,
]);

pub static LOG_R1_DD: rt::Aligned<rt::Align16<()>, rt::Const<[NumberPair; 129]>> = rt::Aligned::new(rt::Const::new([
    NumberPair { lo: 0.0, hi: 0.0 },
    NumberPair { lo: -1.4902732911301337e-14, hi: 0.007843177461040796 },
    NumberPair { lo: -3.527980389655325e-14, hi: 0.01574835696817445 },
    NumberPair { lo: -4.730054772033249e-14, hi: 0.023716526617363343 },
    NumberPair { lo: 7.580310369375161e-15, hi: 0.03174869831457272 },
    NumberPair { lo: -4.9893776716773285e-14, hi: 0.039845908547249564 },
    NumberPair { lo: -8.269399178187412e-15, hi: 0.04391923393484376 },
    NumberPair { lo: 3.0171021061886944e-14, hi: 0.05211600113898385 },
    NumberPair { lo: -1.3352588834854848e-14, hi: 0.06038051098892083 },
    NumberPair { lo: -3.765296820388875e-14, hi: 0.06871389254808946 },
    NumberPair { lo: 5.1128335719851986e-14, hi: 0.07711730334438016 },
    NumberPair { lo: -4.713370778300984e-15, hi: 0.08134563945395712 },
    NumberPair { lo: 3.1218748807418837e-15, hi: 0.08985632912185793 },
    NumberPair { lo: 3.3871241029241416e-14, hi: 0.09844007281321865 },
    NumberPair { lo: -1.3438406228830954e-14, hi: 0.10275973395778237 },
    NumberPair { lo: 3.957125899799804e-14, hi: 0.11145544092528326 },
    NumberPair { lo: 2.3568822182038756e-14, hi: 0.11583181552509814 },
    NumberPair { lo: -3.767012502308738e-14, hi: 0.12464244520731427 },
    NumberPair { lo: 3.1859736349078334e-14, hi: 0.13353139262449076 },
    NumberPair { lo: 5.0900642926060466e-14, hi: 0.13800567301939282 },
    NumberPair { lo: 8.710783796122478e-15, hi: 0.14701474296180095 },
    NumberPair { lo: 6.157896229122976e-16, hi: 0.15154989812720032 },
    NumberPair { lo: 3.821577743916796e-14, hi: 0.16068238169043525 },
    NumberPair { lo: 3.9440046718453496e-14, hi: 0.16528009093906348 },
    NumberPair { lo: -1.6376276414097503e-14, hi: 0.16989903679541385 },
    NumberPair { lo: -3.742530094732263e-14, hi: 0.17920142945774842 },
    NumberPair { lo: -2.5223102140407338e-14, hi: 0.18388527877016259 },
    NumberPair { lo: -1.0320443688698849e-14, hi: 0.1933193110035063 },
    NumberPair { lo: 1.0634128304268335e-14, hi: 0.19806991376208316 },
    NumberPair { lo: 4.541021984976105e-14, hi: 0.20284319251470606 },
    NumberPair { lo: -1.2527395755711364e-14, hi: 0.21245865121420593 },
    NumberPair { lo: -5.204008743405884e-14, hi: 0.21730127569003344 },
    NumberPair { lo: -3.979844515951702e-15, hi: 0.22216746534115828 },
    NumberPair { lo: -1.078736749871691e-14, hi: 0.22705745063535687 },
    NumberPair { lo: 5.015686013791602e-16, hi: 0.2369097470783572 },
    NumberPair { lo: -7.252318953240293e-16, hi: 0.24187253642048745 },
    NumberPair { lo: 2.4688324156011588e-14, hi: 0.2468600779315011 },
    NumberPair { lo: -2.037449094215686e-14, hi: 0.25187261975509045 },
    NumberPair { lo: 4.102651071698446e-14, hi: 0.26197371574153294 },
    NumberPair { lo: -4.996736502345936e-14, hi: 0.2670627852490952 },
    NumberPair { lo: 4.903580708156347e-14, hi: 0.27217788591576664 },
    NumberPair { lo: 5.089628039500759e-14, hi: 0.27731928541618345 },
    NumberPair { lo: 1.1782016386565151e-14, hi: 0.28248725557466514 },
    NumberPair { lo: 5.076326383153408e-14, hi: 0.28768207245173016 },
    NumberPair { lo: 4.727452940514406e-14, hi: 0.29290401643288533 },
    NumberPair { lo: 1.548345993498083e-14, hi: 0.3034304294199046 },
    NumberPair { lo: 2.1522127491642888e-14, hi: 0.30873548164959175 },
    NumberPair { lo: 1.1054030169005386e-14, hi: 0.3140688276249648 },
    NumberPair { lo: -5.534326352070679e-14, hi: 0.31943077076641657 },
    NumberPair { lo: -5.351646604259541e-14, hi: 0.3248216194012912 },
    NumberPair { lo: 5.4612144489920215e-14, hi: 0.33024168687052224 },
    NumberPair { lo: 2.8136969901227338e-14, hi: 0.3356912916381134 },
    NumberPair { lo: -1.156568624616423e-14, hi: 0.3411707574027787 },
    NumberPair { lo: -5.277820018864269e-14, hi: 0.3466804132137895 },
    NumberPair { lo: 2.953765578672408e-14, hi: 0.35222059358932256 },
    NumberPair { lo: 2.0543970779333266e-14, hi: 0.35779163863878694 },
    NumberPair { lo: 5.2479106361060915e-14, hi: 0.36339389418742485 },
    NumberPair { lo: 4.6049893053233095e-14, hi: 0.3690277119056873 },
    NumberPair { lo: -4.1082176222359656e-14, hi: 0.3746934494414518 },
    NumberPair { lo: 5.654806050508992e-14, hi: 0.3803914705559919 },
    NumberPair { lo: -2.9052332860840534e-14, hi: 0.3861221452650625 },
    NumberPair { lo: -2.0784442732439175e-14, hi: 0.3918858499818043 },
    NumberPair { lo: -1.877344369065388e-14, hi: 0.3976829676661282 },
    NumberPair { lo: -1.877344369065388e-14, hi: 0.3976829676661282 },
    NumberPair { lo: -3.935475170804319e-14, hi: 0.403513887976942 },
    NumberPair { lo: 3.5126564702104676e-14, hi: 0.4093790074292656 },
    NumberPair { lo: 2.6835992531130904e-14, hi: 0.41527872955646217 },
    NumberPair { lo: -3.1063837541003616e-14, hi: 0.4212134650763346 },
    NumberPair { lo: 1.4728306164145656e-14, hi: 0.42718363206279264 },
    NumberPair { lo: 4.23575007881984e-14, hi: 0.4331896561229769 },
    NumberPair { lo: 5.1379053454446376e-14, hi: 0.4392319705789305 },
    NumberPair { lo: 5.1379053454446376e-14, hi: 0.4392319705789305 },
    NumberPair { lo: -4.5677810361223653e-14, hi: 0.44531101665540973 },
    NumberPair { lo: -1.0477318104591432e-14, hi: 0.4514272436728106 },
    NumberPair { lo: 3.4386987417436576e-14, hi: 0.457581109247144 },
    NumberPair { lo: -2.721495688261748e-14, hi: 0.4637730794951267 },
    NumberPair { lo: -2.721495688261748e-14, hi: 0.4637730794951267 },
    NumberPair { lo: -1.7009641689260365e-14, hi: 0.47000362924575256 },
    NumberPair { lo: -3.623014231206613e-14, hi: 0.4762732422593672 },
    NumberPair { lo: 5.534430207540162e-14, hi: 0.4825824114525403 },
    NumberPair { lo: 5.534430207540162e-14, hi: 0.4825824114525403 },
    NumberPair { lo: 1.6701557585029567e-14, hi: 0.4889316391312377 },
    NumberPair { lo: 7.337841236291517e-15, hi: 0.4953214372300181 },
    NumberPair { lo: -9.429331319885203e-15, hi: 0.5017523275603253 },
    NumberPair { lo: -9.429331319885203e-15, hi: 0.5017523275603253 },
    NumberPair { lo: -9.222439873281322e-15, hi: 0.5082248420659425 },
    NumberPair { lo: 3.997589633281717e-14, hi: 0.514739523087087 },
    NumberPair { lo: 2.7784788537588388e-14, hi: 0.5212969236332583 },
    NumberPair { lo: 2.7784788537588388e-14, hi: 0.5212969236332583 },
    NumberPair { lo: 2.501330345782681e-14, hi: 0.5278976076646131 },
    NumberPair { lo: -3.823524973407036e-14, hi: 0.534542150383345 },
    NumberPair { lo: -3.823524973407036e-14, hi: 0.534542150383345 },
    NumberPair { lo: -5.4828310811468674e-14, hi: 0.5412311385341582 },
    NumberPair { lo: 1.8472405833748667e-14, hi: 0.5479651707154289 },
    NumberPair { lo: 1.8472405833748667e-14, hi: 0.5479651707154289 },
    NumberPair { lo: 7.95898808074715e-16, hi: 0.5547448577008254 },
    NumberPair { lo: -4.697812205000102e-14, hi: 0.561570822771273 },
    NumberPair { lo: -4.697812205000102e-14, hi: 0.561570822771273 },
    NumberPair { lo: 1.6861599339981048e-14, hi: 0.5684437020589712 },
    NumberPair { lo: -1.2160310058547871e-14, hi: 0.575364144903574 },
    NumberPair { lo: -1.2160310058547871e-14, hi: 0.575364144903574 },
    NumberPair { lo: 2.917923890401381e-14, hi: 0.582332814219626 },
    NumberPair { lo: -2.1007135784857706e-14, hi: 0.5893503868783228 },
    NumberPair { lo: -2.1007135784857706e-14, hi: 0.5893503868783228 },
    NumberPair { lo: -4.140144639843906e-14, hi: 0.5964175541014356 },
    NumberPair { lo: -4.140144639843906e-14, hi: 0.5964175541014356 },
    NumberPair { lo: 1.485009465981797e-14, hi: 0.6035350218702433 },
    NumberPair { lo: -3.1165899173794433e-14, hi: 0.6107035113489019 },
    NumberPair { lo: -3.1165899173794433e-14, hi: 0.6107035113489019 },
    NumberPair { lo: -8.311429400161732e-15, hi: 0.6179237593223661 },
    NumberPair { lo: -8.311429400161732e-15, hi: 0.6179237593223661 },
    NumberPair { lo: -4.0512547504363506e-14, hi: 0.6251965186514781 },
    NumberPair { lo: -4.0512547504363506e-14, hi: 0.6251965186514781 },
    NumberPair { lo: -6.5714011431672766e-15, hi: 0.632522558743517 },
    NumberPair { lo: -3.338591810335787e-14, hi: 0.6399026660411664 },
    NumberPair { lo: -3.338591810335787e-14, hi: 0.6399026660411664 },
    NumberPair { lo: 3.490734460225603e-15, hi: 0.6473376445286476 },
    NumberPair { lo: 3.490734460225603e-15, hi: 0.6473376445286476 },
    NumberPair { lo: -5.404231283494931e-14, hi: 0.6548283162578628 },
    NumberPair { lo: -5.404231283494931e-14, hi: 0.6548283162578628 },
    NumberPair { lo: 9.681087609174425e-15, hi: 0.6623755218931819 },
    NumberPair { lo: 9.681087609174425e-15, hi: 0.6623755218931819 },
    NumberPair { lo: 1.1365989508568034e-14, hi: 0.6699801212783996 },
    NumberPair { lo: 1.1365989508568034e-14, hi: 0.6699801212783996 },
    NumberPair { lo: 5.32517734371131e-14, hi: 0.6776429940239268 },
    NumberPair { lo: 5.32517734371131e-14, hi: 0.6776429940239268 },
    NumberPair { lo: 3.19898201408802e-14, hi: 0.6853650401178584 },
    NumberPair { lo: 3.19898201408802e-14, hi: 0.6853650401178584 },
    NumberPair { lo: 0.0, hi: 0.0 },
]));

/// Degree-7 minimax polynomial log(1 + v) ~ v - v^2 / 2 + ...
/// generated by Sollya with:
/// > P = fpminimax(log(1 + x)/x, 6, [|1, 1, D...|],
///                 [-0x1.69000000000edp-8, 0x1.7f00000000081p-8]);
pub static P_COEFFS: rt::Const<[f64; 6]> = rt::Const::new([
    -0.5,
    0.3333333333332774,
    -0.24999999993354488,
    0.20000000691205155,
    -0.1666726232084424,
    0.14267603557865907,
]);

/// Extra errors from P is from using x^2 to reduce evaluation latency and
/// directional rounding.
pub const P_ERR: f64 = 1.7763568394002505e-15;

/// log(2) with 128-bit precision generated by SageMath with:
/// def format_hex(value):
///     l = hex(value)[2:]
///     n = 8
///     x = [l[i:i + n] for i in range(0, len(l), n)]
///     return "0x" + "'".join(x) + "_u128"
/// (s, m, e) = RealField(128)(2).log().sign_mantissa_exponent();
/// print(format_hex(m));
pub static LOG_2: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -128,
    mantissa: BigInt::<128, 2> { val: array::<2> { data: [14547668686819489455, 12786308645202655659] } },
});

/// -log(r1) with 128-bit precision generated by SageMath with:
///
/// for i in range(129):
///   r = 2^-8 * round( 2^8 / (1 + i*2^(-7)) );
///   s, m, e = RealField(128)(r).log().sign_mantissa_exponent();
///   print("{Sign::POS,", e, ", format_hex(m), "},");
pub static LOG_R1: rt::Const<[DyadicFloat<128, 2>; 129]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -134,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7362612970628610630, 9259589590286829894] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -133,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10507041815882747192, 9296189138325879375] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -133,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15735362421392743869, 13999766298462385244] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13394741748010643207, 9370561799719625600] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5913251314163108200, 11760436437674052708] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2867843795270774674, 12962669892948640264] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12240116866129092309, 15381928562504753361] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -132,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6948360472697022777, 17821181332034936195] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12090341550465503571, 10140380721138316938] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10911442735390444043, 11380505267594797434] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4505164268277807721, 12004497540154483437] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7667232459316798177, 13260453653711882147] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16930472898880619706, 14527190638267221360] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5096940321440473286, 15164660107211554121] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1831473341248883986, 16447919954975071047] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4561634488246326623, 17093758852680454784] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13941970226130358764, 18393978299679976614] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11266334887985286942, 9852877702202384113] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9831694885999918272, 10183021323638886172] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7332100232270349444, 10847773353914781366] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4691162654327867144, 11182408740596920701] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12248503393583370679, 11856267088793110258] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14615020324987947744, 12195518152132290513] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1483768831463746860, 12536336200537837532] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3803215381363232734, 13222731627397242084] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10335405981623034937, 13568338705581840879] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12289032108223151920, 14264447418349412693] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3193192562509791082, 14614980031484262676] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15045122223926526316, 14967185837655269530] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6388794960549506715, 15676681460774987065] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5573163394617117354, 16034004078174759031] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5663968173278918685, 16393065498612040931] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14205624870930473024, 16753882727596677824] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4251978184537183378, 17480853891686895761] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6111986743361759665, 17847043111230844663] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14559257092972197391, 18215058718475406316] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17707321796240987636, 9292459511593076665] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1602413851996983070, 9665124176647100555] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11266334887985286942, 9852877702202384113] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17844693842480434074, 10041591608024734413] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5856858433521382812, 10231275769554577133] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12579027349730527351, 10421940215341294071] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16094655287693467986, 10613595130224743361] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5354785402677244691, 10806250858599849210] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15598423896579292709, 11194606951370110822] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6558189584457041247, 11390328832927735210] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13484964925366918014, 11587094569455859981] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17768998006194798386, 11784915355189696561] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16498136086788555295, 11983802565405040502] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9323796315381572105, 12183767760343318128] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17811350010496707539, 12384822689243584246] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9067688375501273859, 12586979294484987189] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1787456261958433229, 12790249715843353052] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2834712088100944248, 12994646294865682643] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13695752969766300525, 13200181579366502578] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5322235180224194059, 13406868328050166537] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3385888299480756204, 13614719515263364221] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4030063703885597872, 13823748335882264431] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3689423953623966358, 14033968210338895215] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1880529438704071296, 14245392789791548702] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7533651095606670362, 14458035961444191397] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3278219240385807976, 14671911854020062838] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3278219240385807976, 14671911854020062838] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17235063909755049641, 14887034843394857057] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9195640107834307329, 15103419558395102789] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6869041863017260775, 15321080886767590265] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12504450694831335648, 15540033981325935418] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10863259314756135621, 15760294266280626834] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17584980311337609283, 15981877443759167579] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9216864578002625750, 16204799500523203712] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9216864578002625750, 16204799500523203712] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4516466463361123642, 16429076714889824546] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3480744111619545459, 16654725663864527375] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16836539703425341416, 16881763230493662127] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5733591722519439768, 17110206611444510185] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5733591722519439768, 17110206611444510185] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [18187482960062538803, 17340073324821507238] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12433667777233839571, 17571381218227493551] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6505170732938346128, 17804148477079267316] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6505170732938346128, 17804148477079267316] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13222750224444116431, 18038393633187129074] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10305804182347322565, 18274135573608538494] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9930912839281934602, 9255696774893230219] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9930912839281934602, 9255696774893230219] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [219929555511732767, 9375093593491728244] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2375361824724576441, 9495268247011541137] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16293917390858322098, 9616230936675340826] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16293917390858322098, 9616230936675340826] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [135114381573728504, 9737992065713113702] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2463769880235007532, 9860562244731223260] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2463769880235007532, 9860562244731223260] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3365922695277692973, 9983952297261044020] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13702995250182497701, 10108173265494422291] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13702995250182497701, 10108173265494422291] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13680495087839377464, 10233236416213563737] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11169137179212765799, 10359153246923310814] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11169137179212765799, 10359153246923310814] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11210050592391346865, 10485935492194156289] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16094655287693467986, 10613595130224743361] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16094655287693467986, 10613595130224743361] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17567350372979277842, 10742144389633029781] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13695878556805902101, 10871595756485744198] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13695878556805902101, 10871595756485744198] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2103050399220478808, 11001961981576239286] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2103050399220478808, 11001961981576239286] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16522011220454979041, 11133256087961349647] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11697338267373510243, 11265491378768394818] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11697338267373510243, 11265491378768394818] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3485853764682744237, 11398681445284030745] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3485853764682744237, 11398681445284030745] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7460103218942251586, 11532840175337248963] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7460103218942251586, 11532840175337248963] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [828375223850597910, 11667981761989453435] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9464683687897206117, 11804120712545213002] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9464683687897206117, 11804120712545213002] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12640023747240583283, 11941271857897995144] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12640023747240583283, 11941271857897995144] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5275443057572480122, 12079450362225936855] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5275443057572480122, 12079450362225936855] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10062359495789532929, 12218671733053503896] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10062359495789532929, 12218671733053503896] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9216159771693084476, 12358951831695733505] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9216159771693084476, 12358951831695733505] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15422687964212972499, 12500306884102651185] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15422687964212972499, 12500306884102651185] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [463065227184862173, 12642753492122403100] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [463065227184862173, 12642753492122403100] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
]);

/// Logarithm range reduction - Step 2:
///   s(k) = 2^-18 round( 2^18 / (1 + k*2^-14) ) - 1 for k = -91 .. 96
/// Output range:
///   [-0x1.1037c00000040271p-15 , 0x1.108480000008096cp-15]
pub static S2: rt::Const<[f64; 198]> = rt::Const::new(rt::filled(
    [
        0.005584716796875f64,
        0.005523681640625,
        0.005462646484375,
        0.005401611328125,
        0.005336761474609375,
        0.005275726318359375,
        0.005214691162109375,
        0.005153656005859375,
        0.005092620849609375,
        0.005031585693359375,
        0.00496673583984375,
        0.00490570068359375,
        0.00484466552734375,
        0.00478363037109375,
        0.00472259521484375,
        0.00466156005859375,
        0.00460052490234375,
        0.004535675048828125,
        0.004474639892578125,
        0.004413604736328125,
        0.004352569580078125,
        0.004291534423828125,
        0.004230499267578125,
        0.004169464111328125,
        0.0041046142578125,
        0.0040435791015625,
        0.0039825439453125,
        0.0039215087890625,
        0.0038604736328125,
        0.0037994384765625,
        0.0037384033203125,
        0.0036773681640625,
        0.003612518310546875,
        0.003551483154296875,
        0.003490447998046875,
        0.003429412841796875,
        0.003368377685546875,
        0.003307342529296875,
        0.003246307373046875,
        0.003185272216796875,
        0.003124237060546875,
        0.00305938720703125,
        0.00299835205078125,
        0.00293731689453125,
        0.00287628173828125,
        0.00281524658203125,
        0.00275421142578125,
        0.00269317626953125,
        0.00263214111328125,
        0.00257110595703125,
        0.00251007080078125,
        0.00244903564453125,
        0.002384185791015625,
        0.002323150634765625,
        0.002262115478515625,
        0.002201080322265625,
        0.002140045166015625,
        0.002079010009765625,
        0.002017974853515625,
        0.001956939697265625,
        0.001895904541015625,
        0.001834869384765625,
        0.001773834228515625,
        0.001712799072265625,
        0.001651763916015625,
        0.001590728759765625,
        0.001529693603515625,
        0.001468658447265625,
        0.001407623291015625,
        0.0013427734375,
        0.00128173828125,
        0.001220703125,
        0.00115966796875,
        0.0010986328125,
        0.00103759765625,
        0.0009765625,
        0.00091552734375,
        0.0008544921875,
        0.00079345703125,
        0.000732421875,
        0.00067138671875,
        0.0006103515625,
        0.00054931640625,
        0.00048828125,
        0.00042724609375,
        0.0003662109375,
        0.00030517578125,
        0.000244140625,
        0.00018310546875,
        0.0001220703125,
        6.103515625e-05,
        0.0,
        -6.103515625e-05,
        -0.0001220703125,
        -0.00018310546875,
        -0.000244140625,
        -0.00030517578125,
        -0.0003662109375,
        -0.00042724609375,
        -0.00048828125,
        -0.00054931640625,
        -0.0006103515625,
        -0.00067138671875,
        -0.000732421875,
        -0.00079345703125,
        -0.0008544921875,
        -0.00091552734375,
        -0.0009765625,
        -0.00103759765625,
        -0.0010986328125,
        -0.00115966796875,
        -0.001220703125,
        -0.00128173828125,
        -0.0013427734375,
        -0.001399993896484375,
        -0.001461029052734375,
        -0.001522064208984375,
        -0.001583099365234375,
        -0.001644134521484375,
        -0.001705169677734375,
        -0.001766204833984375,
        -0.001827239990234375,
        -0.001888275146484375,
        -0.001949310302734375,
        -0.002010345458984375,
        -0.002071380615234375,
        -0.002132415771484375,
        -0.002193450927734375,
        -0.002254486083984375,
        -0.002315521240234375,
        -0.002376556396484375,
        -0.00243377685546875,
        -0.00249481201171875,
        -0.00255584716796875,
        -0.00261688232421875,
        -0.00267791748046875,
        -0.00273895263671875,
        -0.00279998779296875,
        -0.00286102294921875,
        -0.00292205810546875,
        -0.00298309326171875,
        -0.00304412841796875,
        -0.003101348876953125,
        -0.003162384033203125,
        -0.003223419189453125,
        -0.003284454345703125,
        -0.003345489501953125,
        -0.003406524658203125,
        -0.003467559814453125,
        -0.003528594970703125,
        -0.003589630126953125,
        -0.0036468505859375,
        -0.0037078857421875,
        -0.0037689208984375,
        -0.0038299560546875,
        -0.0038909912109375,
        -0.0039520263671875,
        -0.0040130615234375,
        -0.0040740966796875,
        -0.0041351318359375,
        -0.004192352294921875,
        -0.004253387451171875,
        -0.004314422607421875,
        -0.004375457763671875,
        -0.004436492919921875,
        -0.004497528076171875,
        -0.004558563232421875,
        -0.00461578369140625,
        -0.00467681884765625,
        -0.00473785400390625,
        -0.00479888916015625,
        -0.00485992431640625,
        -0.00492095947265625,
        -0.004978179931640625,
        -0.005039215087890625,
        -0.005100250244140625,
        -0.005161285400390625,
        -0.005222320556640625,
        -0.005283355712890625,
        -0.005340576171875,
        -0.005401611328125,
        -0.005462646484375,
        -0.005523681640625,
        -0.005584716796875,
        -0.005645751953125,
        -0.005702972412109375,
        -0.005764007568359375,
        -0.005825042724609375,
    ],
    0.0f64,
));

/// -log(r) for the second step, generated by SageMath with:
///
/// for i in range(-91, 97):
///   r = 2^-18 * round( 2^18 / (1 + i*2^(-14)) );
///   s, m, e = RealField(128)(r).log().sign_mantissa_exponent();
///   print("{Sign::POS," if (s == -1) else "{Sign::NEG,", e, ",
///         format_hex(m), "},");
pub static LOG_R2: rt::Const<[DyadicFloat<128, 2>; 198]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11592372943736478814, 13149854684310618788] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6727250275169392364, 13006535519384381753] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5550809883062551103, 12863207654739496287] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15335713652252169183, 12719871089319722645] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12400840287435494569, 12567566453913323591] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15398968573916908613, 12424211939808700657] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [684720148640713060, 12280848721693258454] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13395671753094622579, 12137476798509975441] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8032406124531286242, 11994096169201637522] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [184490518458175816, 11850706832710837991] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14523415620368916226, 11698346121019370087] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [18213537915968077729, 11554938822624414339] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4518325227779144758, 11411522813807490305] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8162396572913022837, 11268098093510408332] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13982001816498816054, 11124664660674785926] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14827383890478033859, 10981222514242047702] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13862320271289959027, 10837771653153425337] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17117600654697903257, 10685345563386594867] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4388654449965905148, 10541876724975580640] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17494946560146404043, 10398399168665003583] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10193855952514995151, 10254912893395311085] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10657813423587909332, 10111417898106757356] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11499384953414986992, 9967914181739403386] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7107042197132440129, 9824401743233116896] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12584945688096408532, 9671910219259292796] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [162900923252083122, 9528379787992518092] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15756961669143251022, 9384840631338952999] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11657272949759473872, 9241292748237679602] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11684004018927803860, 18195472275255172951] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14069081216484513961, 17908341596894737281] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8120734306565104196, 17621193459271055036] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2113456581838901680, 17334027860260741760] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11250473801813192160, 17028895276440875574] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10616420049506853987, 16741693656612899500] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13441264610928176382, 16454474568893017255] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [800105284566179945, 16167238011156270024] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16878365009984037025, 15879983981277311215] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14824604353061241417, 15592712477130406373] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15668539190481520672, 15305423496589433077] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8455004041771747595, 15018117037527880851] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15868781395200129039, 14730793097818851066] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16621632741983527062, 14425492255898497181] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4387570512583435886, 14138132255635206510] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13360625341037844026, 13850754768208395667] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12317106607758010271, 13563359791489588190] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11860862709170486362, 13275947323349918985] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16151403511388791546, 12988517361660134234] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10994312407433206933, 12701069904290591301] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6740498037584464149, 12413604949111258635] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6866883060104006761, 12126122493991715677] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12918800235060723642, 11838622536801152765] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10473669337860849405, 11551105075408371040] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13690360409484843522, 11245598590885215987] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5008246845413205325, 10958045020342934052] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12427086194393497320, 10670473939069214715] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14616910926129094997, 10382885344931277026] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8036706432763839987, 10095279235795950356] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8115569420168105110, 9807655609529674302] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13007028718277094877, 9520014463998498594] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3703309874340091007, 9232355797068083000] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16358929251084208853, 17889359213207394455] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16412482538433134661, 17313971780940441667] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4852300006480560941, 16738549293064286252] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8663198176759724459, 16163091745307126138] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5630045192304684835, 15587599133396378379] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10389281581968300840, 15012071453058678960] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11836666012885396993, 14436508700019882610] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1698527795101230310, 13860910870005062610] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2032414408717262210, 13285277958738510601] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10951118017691152958, 12673629547097250013] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10970347070316209679, 12097924267242101349] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8185799226301430195, 11522183893035999490] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4885588277010438806, 10946408420200058712] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8893784942859910464, 10370597844454610687] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17678645626218677167, 9794752161519204293] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2774934880794589753, 18437742734225210848] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9423026568325158954, 17285910913905593587] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15738209294255922160, 16134008853513955502] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15750181887456899604, 14982036544483128173] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13003305819777809158, 13829993978244375680] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12774278174156797216, 12677881146227394221] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12138339616446870839, 11525698039860311730] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6329974011235251612, 10373444650569687494] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4347879750226264739, 18442241939561023539] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3384714827742935082, 16137453977832410801] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4007845770419371875, 13832525398797238871] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4582178941339088727, 11527456185296069488] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15997469940674221213, 18444492640332646533] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17071817882858866226, 13833791572484557861] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -141,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8301195658835127634, 18445618265420290184] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9790227622988366708, 18446181146661574024] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -141,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4943152207653686373, 9223653523285256900] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5687826519406562507, 9223935032625376324] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -140,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16135069600667071572, 13836324847317421094] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11073194514978729619, 9224498120047117381] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7764735785215215796, 11530974622668792698] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10925431156627358461, 13837591948717769333] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -139,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14349672155165698237, 16144350115391229693] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17546508078234823141, 9225624569944753262] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6240624222998489692, 10379144519708041843] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3300952469894377512, 11532734915588798456] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6875156609094794139, 12686395766191917294] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13010519718663517089, 13840127080123869260] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1502468764847309882, 14993928865992702353] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16147276108683894130, 16147801132408042049] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -138,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7358340141148306496, 17301743887981091695] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13721325647377105795, 9227878570662316442] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11110866319556412243, 9804920450526512926] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6103923400052081679, 10381997587891104927] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8850111766843264894, 10959109987064851777] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2251633155865230882, 11536257652357302707] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17367488124882534110, 12113440588078797036] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6991918439115051571, 12690658798540464371] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3318869110504424548, 13231832911312039088] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14037073282221549492, 13809119478853939195] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13660881637020224585, 14386441333804527731] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9431161908860571875, 14963798480478047921] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13838231953719156688, 15541190923189534228] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16904714260126656272, 16118618666254812548] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14899810451219500879, 16696081713990500402] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3251675733926387836, 17273580070714007130] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7445270085651807964, 17851113740743534083] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -137,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4332134255743209024, 18428682728398074821] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5276826262935544640, 9503143518998707651] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3018404956321507475, 9791963336931067040] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12302119160503643199, 10080800820156801247] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2935291690197400675, 10369655970836992435] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17807445997570751708, 10658528791133119351] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7699365236827711169, 10947419283207057432] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17127888095837634585, 11236327449221078892] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11570487240817734186, 11507194908310056473] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6007048671204101378, 11796137323737656709] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10422875528087307854, 12085097419459310556] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7559794457261052249, 12374075197638853505] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13790120257305370296, 12663070660440518307] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9962549001812660741, 12952083810028935074] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1924255400270360222, 13241114648569131373] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7805211205717370506, 13530163178226532324] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8958414521906211767, 13819229401166960700] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12130184391393192551, 14108313319556637021] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1499793658263193162, 14397414935562179654] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9473844113980577467, 14668463775524494263] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10386977248951634870, 14957599686827816926] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15490313559830704878, 15246753302113749101] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11110134767007509831, 15535924623550476620] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4356807549205165915, 15825113653306583641] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15326520726524348732, 16114320393551052746] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14513995853830486303, 16403544846453265042] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8350558601412522516, 16692787014183000254] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14613356543957714476, 16982046898910436824] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14627060960317611690, 17253244133405336835] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7533750881901243043, 17542538350992993020] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16523318046296001757, 17831850291955556534] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14661665966232280526, 18121179958464776722] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -136,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17151220055976324100, 18410527352692802127] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2339640571586587869, 9349946238406090296] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15893419434138614407, 9494637666497929676] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1874607125801040049, 9639337961708592572] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12929597235446406198, 9784047125124952143] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15576339645473765695, 9919720020926628032] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13578344385703688893, 10064446369585189728] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11491289201035193738, 10209181589643293940] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1577681527832687655, 10353925682188601003] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11476951507526341786, 10498678648308971288] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13014310806119573220, 10643440489092465256] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15754471988003461575, 10788211205627343502] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8478335609182741429, 10923941814331881827] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6659342528685293332, 11068729730732681421] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6529796312481583447, 11213526526082788687] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17288079614418705431, 11358332201471252733] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3072866319650698663, 11503146757987323048] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15059612766172002341, 11647970196720449544] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16720221598793400530, 11783750238359046928] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5985393946613179147, 11928590889488719627] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2864324523995315275, 12073440426036867215] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8910724315425002856, 12218298849093729269] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1174628283041690874, 12363166159749746038] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10611545354230796599, 12508042359095558488] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4141034134478372770, 12643871869688170633] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10465607136290029166, 12788765293974852540] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8609566002328210380, 12933667610156249245] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6187542847521395166, 13078578819323792529] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16689490535960306148, 13223498922569115136] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10419131634719675273, 13368427920984050825] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6477217417680282868, 13504306936590017400] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16731298948057535215, 13649253172503864175] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -135,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14187377504730557311, 13794208306795748661] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
]);

/// Logarithm range reduction - Step 3:
///   s(k) = 2^-21 round( 2^21 / (1 + k*2^-21) ) - 1 for k = -69 .. 69
/// Output range:
///   [-0x1.012bb800000800114p-22, 0x1p-22 ]
pub static S3: rt::Const<[f64; 139]> = rt::Const::new([
    3.2901763916015625e-05,
    3.24249267578125e-05,
    3.1948089599609375e-05,
    3.147125244140625e-05,
    3.0994415283203125e-05,
    3.0517578125e-05,
    3.0040740966796875e-05,
    2.956390380859375e-05,
    2.9087066650390625e-05,
    2.86102294921875e-05,
    2.8133392333984375e-05,
    2.765655517578125e-05,
    2.7179718017578125e-05,
    2.6702880859375e-05,
    2.6226043701171875e-05,
    2.574920654296875e-05,
    2.5272369384765625e-05,
    2.47955322265625e-05,
    2.4318695068359375e-05,
    2.384185791015625e-05,
    2.3365020751953125e-05,
    2.288818359375e-05,
    2.2411346435546875e-05,
    2.193450927734375e-05,
    2.1457672119140625e-05,
    2.09808349609375e-05,
    2.0503997802734375e-05,
    2.002716064453125e-05,
    1.9550323486328125e-05,
    1.9073486328125e-05,
    1.8596649169921875e-05,
    1.811981201171875e-05,
    1.7642974853515625e-05,
    1.71661376953125e-05,
    1.6689300537109375e-05,
    1.621246337890625e-05,
    1.5735626220703125e-05,
    1.52587890625e-05,
    1.4781951904296875e-05,
    1.430511474609375e-05,
    1.3828277587890625e-05,
    1.33514404296875e-05,
    1.2874603271484375e-05,
    1.239776611328125e-05,
    1.1920928955078125e-05,
    1.1444091796875e-05,
    1.0967254638671875e-05,
    1.049041748046875e-05,
    1.0013580322265625e-05,
    9.5367431640625e-06,
    9.059906005859375e-06,
    8.58306884765625e-06,
    8.106231689453125e-06,
    7.62939453125e-06,
    7.152557373046875e-06,
    6.67572021484375e-06,
    6.198883056640625e-06,
    5.7220458984375e-06,
    5.245208740234375e-06,
    4.76837158203125e-06,
    4.291534423828125e-06,
    3.814697265625e-06,
    3.337860107421875e-06,
    2.86102294921875e-06,
    2.384185791015625e-06,
    1.9073486328125e-06,
    1.430511474609375e-06,
    9.5367431640625e-07,
    4.76837158203125e-07,
    0.0,
    -4.76837158203125e-07,
    -9.5367431640625e-07,
    -1.430511474609375e-06,
    -1.9073486328125e-06,
    -2.384185791015625e-06,
    -2.86102294921875e-06,
    -3.337860107421875e-06,
    -3.814697265625e-06,
    -4.291534423828125e-06,
    -4.76837158203125e-06,
    -5.245208740234375e-06,
    -5.7220458984375e-06,
    -6.198883056640625e-06,
    -6.67572021484375e-06,
    -7.152557373046875e-06,
    -7.62939453125e-06,
    -8.106231689453125e-06,
    -8.58306884765625e-06,
    -9.059906005859375e-06,
    -9.5367431640625e-06,
    -1.0013580322265625e-05,
    -1.049041748046875e-05,
    -1.0967254638671875e-05,
    -1.1444091796875e-05,
    -1.1920928955078125e-05,
    -1.239776611328125e-05,
    -1.2874603271484375e-05,
    -1.33514404296875e-05,
    -1.3828277587890625e-05,
    -1.430511474609375e-05,
    -1.4781951904296875e-05,
    -1.52587890625e-05,
    -1.5735626220703125e-05,
    -1.621246337890625e-05,
    -1.6689300537109375e-05,
    -1.71661376953125e-05,
    -1.7642974853515625e-05,
    -1.811981201171875e-05,
    -1.8596649169921875e-05,
    -1.9073486328125e-05,
    -1.9550323486328125e-05,
    -2.002716064453125e-05,
    -2.0503997802734375e-05,
    -2.09808349609375e-05,
    -2.1457672119140625e-05,
    -2.193450927734375e-05,
    -2.2411346435546875e-05,
    -2.288818359375e-05,
    -2.3365020751953125e-05,
    -2.384185791015625e-05,
    -2.4318695068359375e-05,
    -2.47955322265625e-05,
    -2.5272369384765625e-05,
    -2.574920654296875e-05,
    -2.6226043701171875e-05,
    -2.6702880859375e-05,
    -2.7179718017578125e-05,
    -2.765655517578125e-05,
    -2.8133392333984375e-05,
    -2.86102294921875e-05,
    -2.9087066650390625e-05,
    -2.956390380859375e-05,
    -3.0040740966796875e-05,
    -3.0517578125e-05,
    -3.0994415283203125e-05,
    -3.147125244140625e-05,
    -3.1948089599609375e-05,
    -3.24249267578125e-05,
    -3.2901763916015625e-05,
]);

/// -log(r) for the third step, generated by SageMath with:
///
/// for i in range(-69, 70):
///   r = 2^-21 * round( 2^21 / (1 + i*2^(-21)) );
///   s, m, e = RealField(128)(r).log().sign_mantissa_exponent();
///   print("{Sign::POS," if (s == -1) else "{Sign::NEG,", e, ",
///         format_hex(m), "},");
pub static LOG_R3: rt::Const<[DyadicFloat<128, 2>; 139]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16401335439915749079, 9943784394107790882] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9219768278019220613, 9799673913162338070] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6678644450752526632, 9655563363501864753] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14823287373358399464, 9511452745126305401] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1076371040935731805, 9367342058035594486] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9836762345369861236, 18446462604459332952] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17520806795842474371, 18158240955416911684] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5015448432060952547, 17870019168943794109] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4013143544286126751, 17581797245039849165] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5854504749633436792, 17293575183704945792] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16868526617099045755, 17005352984938952929] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3032346850312918851, 16717130648741739517] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [651704133662140881, 16428908175113174493] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5680467093883888319, 16140685564053126796] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10614115851319088290, 15852462815561465365] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4489735423731248246, 15564239929638059139] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9779497277528662753, 15276016906282777055] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8603676436713584411, 14987793745495488052] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16517621181492081496, 14699570447276061067] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8724770157191756422, 14411347011624365039] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12310366146549702442, 14123123438540268904] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14007729104889217844, 13834899728023641600] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15538481784957206687, 13546675880074352064] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15165799066907646637, 13258451894692269233] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7694401361978881939, 12970227771877262044] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2917292089864741477, 12682003511629199433] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7169007008650827038, 12393779113947950336] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4878863544735074956, 12105554578833383690] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13911186417570797558, 11817329906285368430] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11778324748427136601, 11529105096303773493] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9427621758810202879, 11240880148888467814] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14347920026611179341, 10952655064039320328] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12122810815948248987, 10664429841756199971] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3324115628121450724, 10376204482038975678] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3511879605132705064, 10087978984887516383] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6340876785771009610, 9799753350301691021] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2007347582810562371, 9511527578281368527] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9838216594095867651, 18446603337652835669] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15157368672970610800, 17870151243873415756] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16506839460672374538, 17293698875224215183] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3504196991192611428, 16717246231704971818] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14190108302035732942, 16140793313315423526] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5901117725040665424, 15564340120055308176] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2843586282814225614, 14987886651924363633] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3859958126908870406, 14411432908922327763] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [875491418226301454, 13834978891048938432] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15791733281099166454, 13258524598303933504] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8252786241374444083, 12682070030687050846] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4772503548979993207, 12105615188198028321] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6500755615945027491, 11529160070836603793] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7670160896646444403, 10952704678602515126] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14042816768023698831, 10376249011495500183] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6016798188633566366, 9799793069515296828] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6379497526151969816, 18446673705323285845] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [18037270654552710210, 17293760721868552657] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3192725436020528172, 16140847188665869818] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14877473748179471240, 14987933105714713048] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [54718474554567995, 13835018473014558072] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2533411927947159336, 12682103290564880609] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15394276873265836821, 11529187558365156380] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17883268287389984784, 10376271276414861106] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6163326164231268098, 18446708889426941013] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11152299654076805781, 16140874126520920596] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3419912813327490, 13835038264110612399] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4997367573433729143, 11529201302194967854] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -147,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6149815409730337880, 18446726481545876789] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -147,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16141114809301493663, 13835048159686950901] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -148,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6148970986187120130, 18446735277622121809] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -149,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15372290246527103796, 18446739675664438612] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: 0,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -148,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16909517160119725807, 9223374235878730410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -147,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12297857529993075116, 9223376434904083116] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -147,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2306056754528937887, 13835067950896250890] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12298279743151600513, 9223380832958982842] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7303210588108756428, 11529228789985662332] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3419929120781442, 13835077846529212497] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -146,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13458142704411805675, 16140928002590681920] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12305035164783394348, 9223389629085559594] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [589445811163326482, 10376315806635786445] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15394277048028503491, 11529242533946545805] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3686333742156730841, 12682169811018361972] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [54718996393094472, 13835097637851759240] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16030396096332330571, 14988026014447261905] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3192726751902318339, 16140954940805394267] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -145,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [743450076106005647, 17293884416926680622] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12413122265946264481, 9223407221405822634] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6593261050109952603, 9799872509230406254] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4819447703202405939, 10376338071937353320] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17469997796736453574, 10952803909526925982] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [6500761208350361206, 11529270021999386393] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14572343832496200875, 12105736409354996702] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17476168185516405435, 12682203071594019062] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [16368206968975953115, 13258670008716715625] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [875508117059149942, 13835137220723348544] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4436440212545629501, 14411604707614179970] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12066985313141399115, 14988072469389472057] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15700984367517758401, 15564540506049486959] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14190150410253022497, 16141008817594486830] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13304081756805704919, 16717477404024733824] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7283531124809608507, 17293946265340490096] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -144,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15733906976529031018, 17870415401542017800] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14142527246398836268, 9223442406314789546] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2295634384058828850, 9511677249301718065] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10952630297733215470, 9799912229731925533] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8411876314762488157, 10088147347605543030] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [3324210733192919807, 10376382602922701634] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7799467271969892479, 10664617995683532423] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [512993521146955905, 10952853525888166477] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [492633834367925955, 11241089193536734874] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [11778503705397852096, 11529324998629368693] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4976252292088818437, 11817560941166199015] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9490789382618784857, 12105797021147356918] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2845827550941090805, 12394033238572973483] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2917609123054757355, 12682269593443179789] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12594680553614106869, 12970506085758106916] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1331154949973216462, 13258742715517885946] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [15827183112212963402, 13546979482722647957] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14008263467540526932, 13835216387372524032] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12599201257766998281, 14123453429467645251] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13337138842286102031, 14411690609008142695] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [2971562295906854749, 14699927925994147446] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8604540227830609319, 14988165380425790584] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5457010010967417227, 15276402972303203192] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9102504748363637946, 15564640701626516351] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1680183576259314759, 15852878568395861144] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5681814556837694529, 16141116572611368652] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [10164804981314065621, 16429354714273169958] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [7645696115297636622, 16717592993381396145] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12546913870459594618, 17005831409936178295] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [5856543181378688204, 17294069963937647492] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [8915310898369403060, 17582308655385934818] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9629616090649455895, 17870547484281171357] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -143,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17811768865489881036, 18158786450623488192] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4919882372561769359, 9223512777206508204] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [1222133779818108055, 9367632397824943544] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17130935985662850864, 9511752087167115657] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [18353950778409640846, 9655871845233090087] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9221928071134672500, 9799991672022932376] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -142,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14241965127025050519, 9944111567536708065] } },
    },
]);

/// Minimax polynomial generated by Sollya with:
/// > P = fpminimax((log(1 + x) - x)/x^2, 3, [|1, 128...|],
///                 [-0x1.01928p-22 , 0x1p-22]);
/// > P;
/// > dirtyinfnorm(log(1 + x)/x - 1 - x*P, [-0x1.01928p-22 , 0x1p-22]);
/// 0x1.ce1e...p-116
pub static BIG_COEFFS: rt::Const<[DyadicFloat<128, 2>; 4]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [9139919541661348187, 14757395303985898391] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [14283318103400833366, 9223372036855068848] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [12285955952845664866, 12297829382473034410] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 9223372036854775808] } },
    },
]);

#[inline]
pub unsafe fn log1p_accurate(e_x: i32, index: i32, m_x: NumberPair) -> f64 {
    rt::local!(DyadicFloat<128, 2>, e_x_f128 = DyadicFloat::<128, 2>::construct_from_value::<f32, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary32 as i32 }, u32, { <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS }, { FPLayoutIEEE754Binary32::FRACTION_LEN }, 0>(e_x as f32));
    let mut sum = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(LOG_2.p(), e_x_f128);
    sum = quick_add_128(sum, *(LOG_R1.p() as *const DyadicFloat<128, 2>).offset(index as isize));
    // fputil::DoubleDouble v4;
    let mut v = quick_add_128(
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(m_x.hi));
            *v
        },
        {
            rt::local!(DyadicFloat<128, 2>, v = DyadicFloat::<128, 2>::construct_from_value::<f64, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary64 as i32 }, usize, { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS }, { FPLayoutIEEE754Binary64::FRACTION_LEN }, { BigInt::<128, 2>::WORD_COUNT }>(m_x.lo));
            *v
        },
    );
    // Skip 2nd range reduction step if |m_x| <= 2^-15.
    if m_x.hi > 3.0517578125e-05 || m_x.hi < -3.0517578125e-05 {
        // Range reduction - Step 2.
        // For k such that: k * 2^-14 - 2^-15 <= m_x.hi < k * 2^-14 + 2^-15,
        // Let s_k = 2^-18 * round( 2^18 / (1 + k*2^-14) ) - 1
        // Then the 2nd reduced argument is:
        //    (1 + s_k) * (1 + m_x) - 1 =
        //  = s_k + m_x + s_k * m_x
        // Output range:
        //   -0x1.1037c00000040271p-15 <= v2.hi + v2.lo <= 0x1.108480000008096cp-15
        let idx2: i32 = rt::f64_to_i32(16384.0 * (m_x.hi + (91.0 * 6.103515625e-05 + 3.0517578125e-05)));
        sum = quick_add_128(sum, *(LOG_R2.p() as *const DyadicFloat<128, 2>).offset(idx2 as isize));
        let mut s2 = rt::room!(DyadicFloat<128, 2>);
        DyadicFloat::construct_from_value::<
            _,
            { BigInt::<128, 2>::WORD_COUNT },
            { FPType::IEEE754_Binary64 as i32 },
            usize,
            { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
            { FPLayoutIEEE754Binary64::FRACTION_LEN },
            { BigInt::<128, 2>::WORD_COUNT },
        >(&raw mut s2, *(S2.p() as *const f64).offset(idx2 as isize));
        v = quick_add_128(
            quick_add_128(v, s2),
            quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const v, &raw const s2),
        );
    }
    // Skip 3rd range reduction step if |v| <= 2^-22.
    if v.exponent > -150 {
        // Range reduction - Step 3.
        // For k such that: k * 2^-21 - 2^-22 <= v2.hi < k * 2^-21 + 2^-22,
        // Let s_k = 2^-21 * round( 2^21 / (1 + k*2^-21) ) - 1
        // Then the 3rd reduced argument is:
        //    v3.hi + v3.lo ~ (1 + s_k) * (1 + v2.hi + v2.lo) - 1
        // Output range:
        //   -0x1.012bb800000800114p-22 <= v3.hi + v3.lo <= 0x1p-22
        let idx3: i32 = rt::f64_to_i32(
            2097152.0 * (DyadicFloat::to_value(&raw const v) + (69.0 * 4.76837158203125e-07 + 2.384185791015625e-07)),
        );
        sum = quick_add_128(sum, *(LOG_R3.p() as *const DyadicFloat<128, 2>).offset(idx3 as isize));
        let mut s3 = rt::room!(DyadicFloat<128, 2>);
        DyadicFloat::construct_from_value::<
            _,
            { BigInt::<128, 2>::WORD_COUNT },
            { FPType::IEEE754_Binary64 as i32 },
            usize,
            { FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS },
            { FPLayoutIEEE754Binary64::FRACTION_LEN },
            { BigInt::<128, 2>::WORD_COUNT },
        >(&raw mut s3, *(S3.p() as *const f64).offset(idx3 as isize));
        v = quick_add_128(
            quick_add_128(v, s3),
            quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const v, &raw const s3),
        );
    }
    // Polynomial approximation
    let mut p =
        quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const v, &raw const (*BIG_COEFFS.p())[0]);
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v,
        &quick_add_128(p, (*BIG_COEFFS.p())[1]),
    );
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v,
        &quick_add_128(p, (*BIG_COEFFS.p())[2]),
    );
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v,
        &quick_add_128(p, (*BIG_COEFFS.p())[3]),
    );
    p = quick_add_128(v, quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(&raw const v, &raw const p));
    let r = quick_add_128(sum, p);
    DyadicFloat::to_value(&raw const r)
}

#[inline]
pub unsafe fn log1p(x: f64) -> f64 {
    let exp_bias = FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
    let xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let mut x_u = xbits.base.uintval();
    let mut x_dd = NumberPair { lo: 0.0, hi: 0.0 };
    let x_exp = xbits.base.get_biased_exponent();
    if x_exp as i32 >= exp_bias {
        // |x| >= 1
        if x_u >= 0x4650_0000_0000_0000 {
            // x >= 2^102 or x is negative, inf, or NaN
            if x_u > FPRepSemIEEE754Binary64::max_normal(Sign::POS).base.uintval() {
                // x <= -1.0 or x is Inf or NaN
                if x_u == 0xbff0_0000_0000_0000 {
                    // x = -1.0
                    return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                        &FPRepSemIEEE754Binary64::inf(Sign::NEG),
                    );
                }
                if xbits.base.is_neg() && !xbits.base.base.is_nan() {
                    // x < -1.0
                    return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                        &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
                    );
                }
                // x is +Inf or NaN
                if xbits.base.base.is_inf() && xbits.base.is_pos() {
                    return x;
                }
                xbits.base.base.is_signaling_nan();
                return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                    &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
                );
            }
            x_dd.hi = x;
        } else {
            x_dd = exact_add_fast2_sum(x, 1.0);
        }
    } else {
        // |x| < 1
        if (xbits.base.get_biased_exponent() as i32)
            < FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS
                - FPLayoutIEEE754Binary64::FRACTION_LEN
                - 1
        {
            // Quick return when |x| < 2^-53.
            // Since log(1 + x) = x - x^2/2 + x^3/3 - ...,
            // for |x| < 2^-53,
            //   x > log(1 + x) > x - x^2 > x(1 - 2^-54) > x - ulp(x)/2
            // Thus,
            //   log(1 + x) = nextafter(x, -inf) for FE_DOWNWARD, or
            //                                       FE_TOWARDZERO and x > 0,
            //              = x                  otherwise.
            if x + x == 0.0 {
                // Handle FTZ/DAZ correctly.
                return x + x;
            }
            let mut tpv: f32 = 0.0;
            rt::store_volatile(&raw mut tpv, 1.0f32);
            let mut tnv: f32 = 0.0;
            rt::store_volatile(&raw mut tnv, -1.0f32);
            let tp: f32 = rt::load_volatile(&raw mut tpv) - 2.9802322e-08;
            let tn: f32 = rt::load_volatile(&raw mut tnv) - 2.9802322e-08;
            let rdp = tp != rt::load_volatile(&raw mut tpv);
            let rdn = tn != rt::load_volatile(&raw mut tnv);
            if x > 0.0 && rdp {
                return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
                    f64,
                    { FPType::IEEE754_Binary64 as i32 },
                    usize,
                >::from_usize(
                    x_u.wrapping_sub(1)
                ));
            }
            if x < 0.0 && rdn {
                return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
                    f64,
                    { FPType::IEEE754_Binary64 as i32 },
                    usize,
                >::from_usize(
                    x_u.wrapping_add(1)
                ));
            }
            return x;
        }
        x_dd = exact_add_fast2_sum(1.0, x);
    }
    // At this point, x_dd is the exact sum of 1 + x:
    //   x_dd.hi + x_dd.lo = x + 1.0 exactly.
    //   |x_dd.hi| >= 2^-54
    //   |x_dd.lo| < ulp(x_dd.hi)

    let xhi_bits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x_dd.hi);
    let xhi_frac = xhi_bits.base.get_mantissa();
    x_u = xhi_bits.base.uintval();
    // Range reduction:
    // Find k such that |x_hi - k * 2^-7| <= 2^-8.
    let idx = (xhi_frac as u64)
        .wrapping_add(1 << (FPLayoutIEEE754Binary64::FRACTION_LEN - 8))
        .wrapping_shr((FPLayoutIEEE754Binary64::FRACTION_LEN - 7) as u32) as i32;
    let x_e = xhi_bits.base.get_exponent().wrapping_add(idx >> 7);
    let e_x = x_e as f64;
    // hi is exact
    // ulp(hi) = ulp(LOG_2_HI) = ulp(LOG_R1_DD[idx].hi) = 2^-43
    let hi = multiply_add(e_x, LOG_2_HI, (*(LOG_R1_DD.p() as *const NumberPair).offset(idx as isize)).hi);
    // lo errors < |e_x| * ulp(LOG_2_LO) + ulp(LOG_R1[idx].lo)
    //           <= 2^11 * 2^(-43-53) = 2^-85
    let lo = multiply_add(e_x, LOG_2_LO, (*(LOG_R1_DD.p() as *const NumberPair).offset(idx as isize)).lo);
    // Error bound of e_x * log(2) - log(r1)
    let err_hi = *(ERR_HI.p() as *const f64).offset((hi == 0.0) as isize);
    // Scale x_dd by 2^(-xh_bits.get_exponent()).
    let s_u = ((x_u & FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_MASK) as isize).wrapping_sub(
        (FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS as isize)
            << FPLayoutIEEE754Binary64::FRACTION_LEN,
    );
    // Normalize arguments:
    //   1 <= m_dd.hi < 2
    //   |m_dd.lo| < 2^-52.
    // This is exact.
    let m_hi = FPRepSemIEEE754Binary64::one(Sign::POS).base.uintval() | xhi_frac;
    let m_lo: usize = if FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
        &FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x_dd.lo).base.abs(),
    ) > x_dd.hi * 5.877471754111438e-39
    {
        bit_cast::<isize, _>(&raw const x_dd.lo).wrapping_sub(s_u) as usize
    } else {
        0
    };
    let m_dd = NumberPair {
        lo: FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
            f64,
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::from_usize(m_lo)),
        hi: FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
            f64,
            { FPType::IEEE754_Binary64 as i32 },
            usize,
        >::from_usize(m_hi)),
    };
    // Perform range reduction:
    //   r * m - 1 = r * (m_dd.hi + m_dd.lo) - 1
    //             = (r * m_dd.hi - 1) + r * m_dd.lo
    //             = v_hi + (v_lo.hi + v_lo.lo)
    // where:
    //   v_hi = r * m_dd.hi - 1          (exact)
    //   v_lo.hi + v_lo.lo = r * m_dd.lo (exact)
    // Bounds on the values:
    //   -0x1.69000000000edp-8 < r * m - 1 < 0x1.7f00000000081p-8
    //   |v_lo.hi| <= |r| * |m_dd.lo| < 2^-52
    //   |v_lo.lo| < ulp(v_lo.hi) <= 2^(-52 - 53) = 2^(-105)
    let r = *(R1.p() as *const f64).offset(idx as isize);
    let v_lo = exact_mult(m_dd.lo, r);
    // Perform exact range reduction

    let v_hi = multiply_add(r, m_dd.hi, -1.0); // Exact.
    // Range reduction output:
    //   -0x1.69000000000edp-8 < v_hi + v_lo < 0x1.7f00000000081p-8
    //   |v_dd.lo| < ulp(v_dd.hi) <= 2^(-7 - 53) = 2^-60
    let mut v_dd = exact_add_fast2_sum(v_hi, v_lo.hi);
    v_dd.lo += v_lo.lo;
    // Exact sum:
    //   r1.hi + r1.lo = e_x * log(2)_hi - log(r)_hi + u
    let r1 = exact_add_fast2_sum(hi, v_dd.hi);
    // Overall error is bounded by:
    //   C * ulp(v_sq) + err_hi
    let v_sq = v_dd.hi * v_dd.hi;
    let p0 = multiply_add(v_dd.hi, (*P_COEFFS.p())[1], (*P_COEFFS.p())[0]);
    let p1 = multiply_add(v_dd.hi, (*P_COEFFS.p())[3], (*P_COEFFS.p())[2]);
    let p2 = multiply_add(v_dd.hi, (*P_COEFFS.p())[5], (*P_COEFFS.p())[4]);
    let p = polyeval_f64_with_f64_with_3_args(v_sq, v_dd.lo + r1.lo + lo, p0, p1, p2);
    let err = multiply_add(v_sq, P_ERR, err_hi);
    let left = r1.hi + (p - err);
    let right = r1.hi + (p + err);
    // Ziv's test to see if fast pass is accurate enough.
    if left == right {
        return left;
    }
    log1p_accurate(x_e, idx, v_dd)
}

/// Error bound of e_x * log(2) - log(r1)
pub static ERR_HI: rt::Const<[f64; 2]> = rt::Const::new([2.5849394142282115e-26, 0.0]);

//===-- Double-precision log2(x) function ---------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log2.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits, FPLayoutIEEE754Binary32, FPRepSemIEEE754Binary64, FPStorage, FPType, eq_fp_rep_impl,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_f64_with_f64_with_3_args;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{
    exact_add_fast2_sum, quick_mult_number_pair,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{LOG_COEFFS, RD};
use crate::third_party::llvm_libc::src::src::__support::math::log_range_reduction::{LogRR, log_range_reduction};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub const LOG2_E: NumberPair = NumberPair { lo: 2.0355273740931033e-17, hi: 1.4426950408889634 };

pub static LOG_R1: rt::Aligned<rt::Align16<()>, rt::Const<[NumberPair; 128]>> = rt::Aligned::new(rt::Const::new([
    NumberPair { lo: 0.0, hi: 0.0 },
    NumberPair { lo: 2.764708154124904e-19, hi: 0.007843177461025893 },
    NumberPair { lo: 1.0021578630528974e-18, hi: 0.015748356968139168 },
    NumberPair { lo: -1.5774243488668215e-18, hi: 0.023716526617316044 },
    NumberPair { lo: 3.0382263084680858e-18, hi: 0.0317486983145803 },
    NumberPair { lo: -3.129547680315208e-18, hi: 0.039845908547199674 },
    NumberPair { lo: 1.4390903347292205e-18, hi: 0.048009219186360606 },
    NumberPair { lo: -3.2835149805605613e-18, hi: 0.05623971832287608 },
    NumberPair { lo: -6.470486661692933e-18, hi: 0.06453852113757118 },
    NumberPair { lo: -2.5298812881248404e-18, hi: 0.06871389254805181 },
    NumberPair { lo: 2.5654358635266204e-18, hi: 0.07711730334443129 },
    NumberPair { lo: 6.769872319991152e-18, hi: 0.08559193033540351 },
    NumberPair { lo: -6.273760163689594e-19, hi: 0.08985632912186105 },
    NumberPair { lo: -4.439009633675136e-18, hi: 0.09844007281325252 },
    NumberPair { lo: -1.73705104015906e-18, hi: 0.1070981355563671 },
    NumberPair { lo: 5.685957919022839e-18, hi: 0.11145544092532282 },
    NumberPair { lo: -2.8375497328444e-18, hi: 0.1202274269981598 },
    NumberPair { lo: -5.808912678940971e-18, hi: 0.1246424452072766 },
    NumberPair { lo: -3.664457663660085e-18, hi: 0.13353139262452263 },
    NumberPair { lo: -3.082753002960249e-18, hi: 0.13800567301944372 },
    NumberPair { lo: -4.46694718500102e-18, hi: 0.14701474296180966 },
    NumberPair { lo: 5.1669593684615594e-18, hi: 0.15154989812720093 },
    NumberPair { lo: -3.650183553047837e-18, hi: 0.16068238169047347 },
    NumberPair { lo: -6.262313551919987e-19, hi: 0.16528009093910292 },
    NumberPair { lo: -1.5833038914101321e-18, hi: 0.17453941635189968 },
    NumberPair { lo: -1.0785017454858423e-17, hi: 0.179201429457711 },
    NumberPair { lo: -7.432164219196925e-18, hi: 0.18859116980755003 },
    NumberPair { lo: 4.630440315107144e-18, hi: 0.19331931100349597 },
    NumberPair { lo: 3.742843482461439e-18, hi: 0.1980699137620938 },
    NumberPair { lo: 1.2053243216686129e-17, hi: 0.2076393647782445 },
    NumberPair { lo: -9.63115306272449e-18, hi: 0.2124586512141934 },
    NumberPair { lo: 1.6168452453763015e-18, hi: 0.2173012756899814 },
    NumberPair { lo: 9.551415762738488e-18, hi: 0.22705745063534608 },
    NumberPair { lo: 5.774320510479237e-18, hi: 0.23197146543777514 },
    NumberPair { lo: 1.9682402978398164e-18, hi: 0.2369097470783577 },
    NumberPair { lo: -3.5869293176775316e-18, hi: 0.24187253642048673 },
    NumberPair { lo: 1.361743371748368e-17, hi: 0.24686007793152578 },
    NumberPair { lo: 2.502843296152504e-17, hi: 0.2569104137850272 },
    NumberPair { lo: 3.769957084925505e-18, hi: 0.26197371574157396 },
    NumberPair { lo: -7.32891532732017e-18, hi: 0.26706278524904525 },
    NumberPair { lo: 1.9460544362807653e-17, hi: 0.27217788591581565 },
    NumberPair { lo: -7.44528405583513e-18, hi: 0.27731928541623435 },
    NumberPair { lo: 2.607160616442564e-17, hi: 0.2876820724517809 },
    NumberPair { lo: -2.097144388760612e-17, hi: 0.2929040164329326 },
    NumberPair { lo: -1.720695867445866e-17, hi: 0.29815337231907635 },
    NumberPair { lo: -4.151258540103992e-18, hi: 0.3034304294199201 },
    NumberPair { lo: -1.6199186085148102e-17, hi: 0.3087354816496133 },
    NumberPair { lo: 7.311073985078525e-18, hi: 0.31406882762497584 },
    NumberPair { lo: 1.354256857264811e-18, hi: 0.3194307707663612 },
    NumberPair { lo: -3.7162556628635935e-18, hi: 0.32482161940123766 },
    NumberPair { lo: -1.0828321637483858e-17, hi: 0.33024168687057687 },
    NumberPair { lo: -7.183773020381283e-18, hi: 0.33569129163814154 },
    NumberPair { lo: -1.9366790062602867e-17, hi: 0.34117075740276714 },
    NumberPair { lo: 1.2904632283500345e-17, hi: 0.3466804132137367 },
    NumberPair { lo: 5.7233316949182485e-18, hi: 0.3522205935893521 },
    NumberPair { lo: 4.844823767868267e-18, hi: 0.3577916386388075 },
    NumberPair { lo: 2.106844752226605e-17, hi: 0.3633938941874773 },
    NumberPair { lo: -2.4362468710901017e-17, hi: 0.36902771190573336 },
    NumberPair { lo: -3.9243112288632396e-18, hi: 0.3746934494414107 },
    NumberPair { lo: -1.7802599561805317e-17, hi: 0.38039147055604844 },
    NumberPair { lo: -2.0000766892692867e-17, hi: 0.38612214526503347 },
    NumberPair { lo: -2.3272171948746268e-17, hi: 0.39188584998178355 },
    NumberPair { lo: -1.067457448873493e-17, hi: 0.39768296766610944 },
    NumberPair { lo: 2.654514918604821e-18, hi: 0.40351388797690263 },
    NumberPair { lo: -1.1994027281528269e-17, hi: 0.4093790074293007 },
    NumberPair { lo: -1.1994027281528269e-17, hi: 0.4093790074293007 },
    NumberPair { lo: 2.4106486433372258e-17, hi: 0.415278729556489 },
    NumberPair { lo: 2.2407148500765553e-17, hi: 0.42121346507630353 },
    NumberPair { lo: 1.7851087862331565e-17, hi: 0.42718363206280735 },
    NumberPair { lo: 2.4923987486736457e-18, hi: 0.43318965612301924 },
    NumberPair { lo: -2.427258569837063e-17, hi: 0.4392319705789819 },
    NumberPair { lo: -2.427258569837063e-17, hi: 0.4392319705789819 },
    NumberPair { lo: 7.867102101536607e-18, hi: 0.44531101665536404 },
    NumberPair { lo: 1.4289478116296355e-17, hi: 0.4514272436728001 },
    NumberPair { lo: 2.558480528798173e-17, hi: 0.4575811092471784 },
    NumberPair { lo: -1.4492779301143943e-17, hi: 0.4637730794950995 },
    NumberPair { lo: -2.3229412495470032e-17, hi: 0.4700036292457356 },
    NumberPair { lo: -2.3229412495470032e-17, hi: 0.4700036292457356 },
    NumberPair { lo: 1.8639441945228713e-17, hi: 0.47627324225933093 },
    NumberPair { lo: -3.1570216243602197e-19, hi: 0.48258241145259567 },
    NumberPair { lo: -7.298935579038195e-18, hi: 0.4889316391312544 },
    NumberPair { lo: -7.298935579038195e-18, hi: 0.4889316391312544 },
    NumberPair { lo: 1.0369273765482855e-17, hi: 0.4953214372300254 },
    NumberPair { lo: 7.564389428626968e-18, hi: 0.5017523275603158 },
    NumberPair { lo: -7.588768892523324e-18, hi: 0.5082248420659333 },
    NumberPair { lo: -7.588768892523324e-18, hi: 0.5082248420659333 },
    NumberPair { lo: 7.867446311535213e-18, hi: 0.514739523087127 },
    NumberPair { lo: 2.9212921959474365e-17, hi: 0.5212969236332861 },
    NumberPair { lo: 2.9212921959474365e-17, hi: 0.5212969236332861 },
    NumberPair { lo: 3.3285403760785623e-17, hi: 0.5278976076646381 },
    NumberPair { lo: -4.357768696497742e-17, hi: 0.5345421503833068 },
    NumberPair { lo: -4.357768696497742e-17, hi: 0.5345421503833068 },
    NumberPair { lo: 1.6706605014060776e-17, hi: 0.5412311385341033 },
    NumberPair { lo: 4.2703624971069435e-17, hi: 0.5479651707154474 },
    NumberPair { lo: 4.2703624971069435e-17, hi: 0.5479651707154474 },
    NumberPair { lo: 1.874269083710547e-17, hi: 0.5547448577008262 },
    NumberPair { lo: -1.5688108356895506e-17, hi: 0.561570822771226 },
    NumberPair { lo: -1.5688108356895506e-17, hi: 0.561570822771226 },
    NumberPair { lo: -1.379063432133071e-17, hi: 0.5684437020589881 },
    NumberPair { lo: 5.214321232885128e-17, hi: 0.5753641449035618 },
    NumberPair { lo: 5.214321232885128e-17, hi: 0.5753641449035618 },
    NumberPair { lo: -1.9626643627806023e-17, hi: 0.5823328142196552 },
    NumberPair { lo: -2.3920619442246964e-17, hi: 0.5893503868783018 },
    NumberPair { lo: -2.3920619442246964e-17, hi: 0.5893503868783018 },
    NumberPair { lo: 9.872420079277536e-18, hi: 0.5964175541013942 },
    NumberPair { lo: 9.872420079277536e-18, hi: 0.5964175541013942 },
    NumberPair { lo: -2.6893870159130116e-17, hi: 0.6035350218702582 },
    NumberPair { lo: 3.1367818172463465e-17, hi: 0.6107035113488707 },
    NumberPair { lo: 3.1367818172463465e-17, hi: 0.6107035113488707 },
    NumberPair { lo: 1.524328452694178e-17, hi: 0.6179237593223578 },
    NumberPair { lo: 1.524328452694178e-17, hi: 0.6179237593223578 },
    NumberPair { lo: 1.0592894454709713e-17, hi: 0.6251965186514375 },
    NumberPair { lo: -2.1085297878853066e-17, hi: 0.6325225587435105 },
    NumberPair { lo: -2.1085297878853066e-17, hi: 0.6325225587435105 },
    NumberPair { lo: 3.1794937859343885e-17, hi: 0.639902666041133 },
    NumberPair { lo: 3.1794937859343885e-17, hi: 0.639902666041133 },
    NumberPair { lo: 4.904308388761765e-17, hi: 0.6473376445286511 },
    NumberPair { lo: 4.904308388761765e-17, hi: 0.6473376445286511 },
    NumberPair { lo: 2.5548464295814284e-17, hi: 0.6548283162578087 },
    NumberPair { lo: 2.5548464295814284e-17, hi: 0.6548283162578087 },
    NumberPair { lo: 2.21472949355624e-17, hi: 0.6623755218931916 },
    NumberPair { lo: 2.21472949355624e-17, hi: 0.6623755218931916 },
    NumberPair { lo: 4.17146573914374e-17, hi: 0.6699801212784109 },
    NumberPair { lo: 4.17146573914374e-17, hi: 0.6699801212784109 },
    NumberPair { lo: -3.8931744894412815e-17, hi: 0.6776429940239801 },
    NumberPair { lo: -3.8931744894412815e-17, hi: 0.6776429940239801 },
    NumberPair { lo: 1.5397031675690708e-17, hi: 0.6853650401178903 },
    NumberPair { lo: 0.0, hi: 0.0 },
]));

/// Extra errors from P is from using x^2 to reduce evaluation latency.
pub const P_ERR: f64 = 1.7763568394002505e-15;

pub static LOG2_TABLE: rt::Aligned<rt::Align16<()>, rt::Const<LogRR>> = rt::Aligned::new(rt::Const::new(LogRR {
    step_1: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16772057448106919274, 13358763982573877978] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11825055124485538512, 13411565969028592050] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2235685945655133789, 10098696706198061385] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3322539353599556288, 13518863038799063791] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12307227420189266468, 16966723327322222626] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3553703972299498243, 10221364862729381990] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5798837427404706828, 11973672775718813808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15719972580266289116, 13740522829321495353] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2511806614676510414, 14629476979112300399] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15652784898116800005, 16418598512369739728] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10778988450671267653, 18222882273245210441] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2611803642354027774, 9565395363074034013] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10509036725167350660, 10479152945938347670] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2474231698234417297, 11400821948284044555] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4202925053794409178, 11864666275990578645] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4519364695360394753, 12798462656569083989] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14869948898670362011, 13268450637583754736] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6114746381088939747, 14214697799452824371] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5879071468188100409, 14690994364880389165] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17530688564995903608, 15650028822380293222] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9322159883034751029, 16132805635252576311] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3145488210540819485, 17104977732456847346] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2333695201061440915, 17594413559152590319] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1380494131746615339, 9290044119106626285] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6091133778453003593, 9538184672925826913] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12140581903613701161, 10037963484727788433] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10953919221114422045, 10289623775737037230] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2375680317183654248, 10542479607056786024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1318366057227443652, 11051823708199142189] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6511798386829767531, 11308335300528012281] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5644129855679649940, 11566089084588070003] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2829060088817905366, 12085371763369493447] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17535263589982921012, 12346925372695586020] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7740710627973143925, 12609770610020610593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2378013272065819536, 12873920295552138073] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7872450526183574322, 13139387441322872859] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9935762479229934397, 13674327144012278159] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15385745117605448272, 13943826719224797521] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6114746381088939747, 14214697799452824371] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9860045220721403835, 14486954415529516027] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5106976818888306060, 14760610814703801209] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13828825937256948830, 15312181060378489024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8868134970049974620, 15590124524304105384] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1385390593064324560, 15869527015720976255] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16873734891750988939, 16150403933442776027] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12593579904858193464, 16432770921359417796] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8171832903696096506, 16716643873665407764] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11938300347243199414, 17002038940228371998] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3613321786133336773, 17288972532102289486] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15747634659734973104, 17577461327190137463] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5493879893477047582, 17867522276060834522] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13599111284626689333, 18159172607925554374] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14844760756484273384, 9226214918389339416] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11185252550375454506, 9373655883854431431] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9797967037911726086, 9521918251692949003] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13368852129535701665, 9671011225364641742] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1412577395624562998, 9820944163882323653] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [362427339212794177, 9971726585337201671] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10076597876791410002, 10123368170524642522] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [318300113065536272, 10275878766673831430] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17243284065718590822, 10429268391284915538] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12557192489609577801, 10583547236077370735] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7941722583815829625, 10738725671053483129] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1079915725753759753, 10894814248680996234] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1079915725753759753, 10894814248680996234] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1318366057227443652, 11051823708199142189] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3831413545473321448, 11209764980052450605] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2768989040560657340, 11368649190456912237] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4983189198381309386, 11528487666103267125] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4633266920959774268, 11689291939002388590] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4633266920959774268, 11689291939002388590] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14607375828056600307, 11851073751477946017] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8510757512090084051, 12013845061311751275] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9210907800804346043, 12177618047047426433] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14014189943567109393, 12342405113458274824] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15803170686828057293, 12508218897185494022] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15803170686828057293, 12508218897185494022] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3761331883580549187, 12675072272553138729] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13488929217345677202, 12842978357566524569] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12832736444708326948, 13011950520101061187] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12832736444708326948, 13011950520101061187] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16796968034096972049, 13182002384288815606] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14857907891821182585, 13353147837110435509] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15726171989767192826, 13525401035200407763] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15726171989767192826, 13525401035200407763] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17552315049892202906, 13698776411873991235] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12559640720268432411, 13873288684384545720] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12559640720268432411, 13873288684384545720] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7789069856384022555, 14048952861420381808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1627266194865485768, 14225784250850680942] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1627266194865485768, 14225784250850680942] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4261758524580788546, 14403798467730482046] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4450234279948162710, 14583011442575202336] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4450234279948162710, 14583011442575202336] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [748414122318168480, 14763439429915656698] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6608718204244939233, 14945099017145063940] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6608718204244939233, 14945099017145063940] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9207057831265119150, 15128007133670080940] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13828825937256948830, 15312181060378489024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13828825937256948830, 15312181060378489024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10244982404681291811, 15497638439436772765] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6636756727736349541, 15684397284431481793] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6636756727736349541, 15684397284431481793] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13211202921057571147, 15872475990868953410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13211202921057571147, 15872475990868953410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12720171263672904325, 16061893347048700115] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4776672290136783638, 16252668545326534115] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4776672290136783638, 16252668545326534115] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5564858261641185159, 16444821193784313244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5564858261641185159, 16444821193784313244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10218024006475078879, 16638371328324052305] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3723489112635254076, 16833339425205053827] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3723489112635254076, 16833339425205053827] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18099665519003928921, 17029746414043675943] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18099665519003928921, 17029746414043675943] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3497965704259211161, 17227613691296376140] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3497965704259211161, 17227613691296376140] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9476641297113279444, 17426963134247751813] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9476641297113279444, 17426963134247751813] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7276840307841268592, 17627817115526446183] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7276840307841268592, 17627817115526446183] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4565943597582276230, 17830198518173005449] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4565943597582276230, 17830198518173005449] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7238981678587003310, 18034130751285065117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7238981678587003310, 18034130751285065117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1024861384528500600, 18239637766266615248] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
        },
    ],
    step_2: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13100950804120896650, 13332367219285640193] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18423991611996375312, 13125258809071630891] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5931832492673347288, 12918137806192788622] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17905778571516902805, 12711004209117694647] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18146194480482246211, 12503858016314650856] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3409046010947266370, 12296699226251679694] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3780769034275567283, 12089527837396524093] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8884814725223802200, 11882343848216647408] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4387172653753535978, 11675147257179233347] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8120268072196180355, 11467938062751185901] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13591373739141405474, 11260716263399129279] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6896093594036606404, 11053481857589407839] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1696546652624966435, 10846234843788086018] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [30391286556252231, 10638975220460948266] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8077758875615889922, 10431702986073498977] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14652236877071128861, 10224418139090962422] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6202737960558007734, 10017120677978282680] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18326115502604625443, 9809810601200123567] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2429456790852628694, 9602487907220868575] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12393712151901760779, 9343316794467889103] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9674024913752597927, 18271931412340236068] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4911184778186289380, 17857203991357121161] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3669047889005512973, 17442451322912816148] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13761273411557140496, 17027673403933142317] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7538191016784576177, 16612870231343359447] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [139371458964587037, 16198041802068165667] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16297658925681706087, 15783188113031697321] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1034616746469049086, 15368309161157528836] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6288499032554097889, 14953404943368672575] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7838424793849917330, 14538475456587578710] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16607260192960266367, 14123520697736135079] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4727581906166340665, 13708540663735667053] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15305321832135350281, 13293535351506937393] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13158954025945540752, 12878504757970146121] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11489520522644728768, 12463448880044930376] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13312612614201383054, 12048367714650364280] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7459698824569476621, 11633261258704958801] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [701773675495303334, 11218129509126661614] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12208068994347909531, 10802972462832856964] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11892801616106949986, 10387790116740365532] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5563860095821259543, 9972582467765444293] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8618731084718830755, 9557349512823786380] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1042206606355705059, 18284182497661041898] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15263638288771732071, 17453615345400426074] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1598483958410560355, 16622997562693726860] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8627507899904801226, 15792329143367817039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2348719353778390411, 14961610081248440340] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7203988626272871821, 14130840370160211155] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5749439292444698326, 13300020003926614269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2797419553839335690, 12469148976370004581] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14221812990367008416, 11638227281311606829] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17319609809683567627, 10807254912571515317] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10302123897554581287, 9976231863968693636] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11342438881125565391, 18290316258641948777] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7193679069429270259, 16628067404890117828] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1271001975838595203, 14965717154313034025] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12238141900129459116, 13303265494539573335] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3299305228645246103, 11640712413196347544] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [994671750072156314, 9978057897907703698] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15944236589187110000, 16630603872591447110] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9763862843081667353, 13304889031960446064] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8999764135180252204, 9978971249157503298] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5120792407633924417, 13305700998826367914] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6437884892068803811, 13306107031814072724] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9396949327008607734, 13306919196921655099] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1518218450258967056, 13307325329050609317] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7168036945908228661, 9980798620676793600] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13186007502395680725, 13308137692481542092] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10119131417810364112, 16635679904740753279] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16842614936099791562, 9981712641130086532] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8336747990476797095, 11645686924925045613] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3782263525303379163, 13309762816162671259] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4009941207986450534, 14973940327252653893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [546261855840330564, 16638219470606957539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2069866231028193510, 18302600258639820376] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13551769286970670524, 9983541351883877647] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13024686740622834936, 10815833409204775227] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13858089275973344185, 11648176307493134918] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6139085272951705872, 12480570052960626901] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13587473672038135596, 13313014651820059823] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5499153144709551286, 14145510110285381080] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13171666458587323204, 14978056434571677089] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8090597117930564357, 15810653630895173573] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3045995217781713737, 16643301705473235834] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7244526379156496902, 17476000664524369034] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1438616016382782523, 18308750514268218475] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3430070532700440630, 9570775630462784937] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4075786147575828254, 9987201455359174823] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3498152317271471721, 10403652734934812590] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10990655675681605725, 10820129472301802559] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8122977414817606083, 11236631670572819819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14809346059056851946, 11653159332861110363] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8590081286904722225, 12069712462280491232] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10721266833902187480, 12486291061945350650] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7031448054087632694, 12902895134970648168] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17140292420926806476, 13319524684471914800] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16891596939941048784, 13736179713565253167] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9148836927761600336, 14152860225367337633] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3145872598613372274, 14569566222995414446] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13073567423626213791, 14986297709567301878] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2115631615250017278, 15403054688201390368] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11741653466146869047, 15819837162016642655] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15089006595065689583, 16236645134132593926] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10942757182966980111, 16653478607669351951] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7825723942533076676, 17070337585747597224] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8879445531215620446, 17487222071488583104] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15983089873762552187, 17904132068014135955] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16217107763437514988, 18321067578446655287] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12229448838930998647, 9369014302954556947] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3290179541489779418, 9525383061967921105] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18071267297389684917, 9733885906858536336] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [968898949685184839, 9942401514559687374] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5649292801159892876, 10150929886633936149] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17173553027571993453, 10359471024644131571] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12468178089248632014, 10568024930153409597] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2745697109435365616, 10776591604725193299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2535347802135536029, 10985171049923192936] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17557662184348095484, 11193763267311406025] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14549617854173426490, 11402368258454117413] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2167709342201168832, 11610986024915899343] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1608156705701744646, 11819616568261611526] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17624861924535028303, 12028259890056401213] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9945259278082810127, 12236915991865703267] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12658158534869329925, 12445584875255240227] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14192101711669092536, 12654266541791022385] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3712749391154566124, 12862960993039347854] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17918746364913685825, 13071668230566802636] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3768772357761725541, 13280388255940260700] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13648758453070040775, 13489121070726884042] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13556396963160009589, 13697866676494122766] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5279366227342576538, 13906625074809715148] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1398815239409493685, 14115396267241687708] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [692207501755852080, 14324180255358355282] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [829159124045355167, 14532977040728321092] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11466929952511635739, 14741786624920476816] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12405482505330329006, 14950609009504002661] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4376208363383567645, 15159444196048367431] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4890516549498564388, 15368292186123328598] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7595175155771694906, 15577152981298932375] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15815017910312008661, 15786026583145513785] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2709210406010120902, 15994912993233696734] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [955408177656676181, 16203812213134394077] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17934433139140845243, 16360495035444544917] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6843430030804905662, 16569416676298020880] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3683128203694111874, 16778351131285512082] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10384228459850455224, 16987298401979015582] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12586574251355880198, 17196258489950817729] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16289869877331319616, 17405231396773494231] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11119102159639509030, 17614217124019910228] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7778766053625244831, 17823215673263220361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2122089534382735755, 18032227046076868845] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13409358341932510209, 18241251244034589538] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6144023952744796217, 9225144134355203008] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16821407873527696231, 9329669060839315819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6573450353053877905, 9434200402256934813] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5798931943555564694, 9538738159395506562] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7690540199250397299, 9643282333042622640] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16242074566707652892, 9747832923986019656] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2223511557544558251, 9852389933013579292] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6931677413252036709, 9956953360913328333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6334976997735145949, 10061523208473438710] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15227599149428735960, 10166099476482227530] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7118159145022856405, 10270682165728157116] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [340990054591331205, 10375271276999835038] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15242252220056032378, 10479866811086014151] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6671176912553862833, 10558317677097230989] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5968135665799369179, 10662924453007160867] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9260138190526194883, 10767537653901411709] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2077445278914403047, 10872157280569281509] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1941680540154344154, 10976783333800213714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16715038703548267392, 11081415814383797262] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3152023674594814202, 11186054723109766620] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10121231740764571149, 11290700060768001812] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8435164628532617606, 11395351828148528464] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16030701567934053881, 11500010026041517833] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1991471056768593828, 11604674655237286848] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12134054881635539405, 11709345716526298139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18096009225967682925, 11814023210699160081] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6434611781448202229, 11918707138546626825] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12588504568180352259, 12023397500859598332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7468587012006671152, 12128094298429120415] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5613115702350902383, 12232797532046384769] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7525460264117766397, 12337507202502729010] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16002263315579881894, 12442223310589636710] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2609107027360002046, 12520764616826083926] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15454491519646668113, 12625491992671424162] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12378467190978322548, 12730225808324660561] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [912763913443406542, 12834966064577824350] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2046221684966987563, 12939712762223092882] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12383885519388575449, 13044465902052789674] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3403523462876277740, 13149225484859384443] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13149875222137869964, 13253991511435493137] } },
        },
    ],
    step_3: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2806523478942403771, 16632824128378749294] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5428806116971561105, 16424917742655393994] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7241073621784596732, 16217011257798259301] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11090383278998211193, 16009104673807250677] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17329192318703633955, 15801197990682273584] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5368609083856356634, 15593291208423233485] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7465364567202280985, 15385384327030035840] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16488087284806558996, 15177477346502586111] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4364042591828399294, 14969570266840789761] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14312848293122736614, 14761663088044552249] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13272517295606386795, 14553755810113779038] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2579917292546580941, 14345848433048375589] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17970766005580846357, 14137940956848247361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [452417910758682645, 13930033381513299818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17664788365053374915, 13722125707043438417] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5625931816414121383, 13514217933438568622] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8539710003964710951, 13306310060698595891] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12775090536580721568, 13098402088823425685] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2206374355969994272, 12890494017812963465] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13553423199741763500, 12682585847667114689] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7254446327368927462, 12474677578385784819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15039948351782248952, 12266769209968879313] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10805515965309938089, 12058860742416303632] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2845533550120510575, 11850952175727963235] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15406434346396992364, 11643043509903763580] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14899719399371125538, 11435134744943610128] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2135673169732194779, 11227225880847408338] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12323358775476751746, 11019316917615063667] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4390148791489685737, 10811407855246481576] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8555673081047672907, 10603498693741567522] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15651349595377558771, 10395589433100226964] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14013867762879809499, 10187680073322365361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7931927804631067449, 9979770614407888171] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17646235976165810874, 9771861056356700851] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5562523514408462956, 9563951399168708861] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5378750395399224346, 9356041642843817657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4362528193859229218, 18296263574763865395] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12463542270233922609, 17880443665565918879] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13700944243710918432, 17464623558093606682] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [172346234188183304, 17048803252346739719] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14326049888496863044, 16632982748325128902] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1387084274106679760, 16217162046028585148] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12271381173290120669, 15801341145456919368] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [671580755653802329, 15385520046609942478] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7524462798547729717, 14969698749487465389] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13436984580679937042, 14553877254089299015] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12473247660223058727, 14138055560415254269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12154488358060004640, 13722233668465142063] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15012324167297394337, 13306411578238773309] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [142000162756301891, 12890589289735958920] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15436099852697620924, 12474766802956509805] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11563838998591017462, 12058944117900236878] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7991752761633122264, 11643121234566951049] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [749965817309310835, 11227298152956463229] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17772415059609206625, 10811474873068584327] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8216375641833529872, 10395651394903125256] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8483148123021530799, 9979827718459896924] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13090840435002907023, 9564003843738710241] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4688948951916439361, 18296359541478752235] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13799161702751445444, 17464710998923410922] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12610193903199075036, 16633062059811018363] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5580667459191755237, 15801412724141196375] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5636444220297650320, 14969762991913566774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15723862871776385512, 14138112863127751376] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10362975826589389960, 13306462337783371998] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9434506485912616869, 12474811415880050454] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4392853909927469649, 11643160097417408559] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13606306004533208190, 10811508382395068126] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8570044192047112515, 9979856270812650970] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12279689490490459051, 18296407525339557806] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7936910989653098897, 16633101715932147475] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16351385810759117291, 14969795113402314570] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11356613860349511505, 13306487717749302715] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2166900247790433007, 11643179528972355531] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14930573142095794857, 9979870547070716637] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [992450667641816352, 16633121544087259310] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [866745657598153096, 13306500407780676402] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17363672451159647567, 9979877685220171785] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15334019098358835632, 13306506752808465387] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17333500161004969888, 13306509925325385423] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7547205785693837999, 13306516270365276593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1813532640024811355, 13306519442888247731] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4277444946901076561, 9979891961559926930] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3795847006978733324, 13306525787940241123] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8120319803813903988, 16633161200586579227] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [632725119960977633, 9979899099750227014] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3582872608022060663, 11643218392341689156] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17167737775747991347, 13306538478068432434] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1040887915493964847, 14969859356931213246] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8602940826054321649, 16633181028930787986] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2534162146577903297, 18296503494067913054] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1184228008673053042, 9979913376171672424] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5353213428063542233, 10811575401878919884] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6607708714729465163, 11643237824156077108] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7761517535721362554, 12474900643003522297] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3161850803894077692, 13306563858421633653] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15582833861103604137, 14138227470410789377] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3991805145482457338, 14969891478971367674] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11123287816984602585, 15801555884103746745] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15905056203622942581, 16633220685808304795] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7245131132266810005, 17464885884085420029] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2478543038356190952, 18296551478935470651] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5236931427266339694, 9564108735179417433] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15816610523367460410, 9979941929177945440] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10499419251460169432, 10395775321463508451] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17913499079463882102, 10811608912036295568] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16336939611951984622, 11227442700896495896] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7484764403128534976, 11643276688044298539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16508940474989450721, 12059110873479892600] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18211411540668183677, 12474945257203467185] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10831083817480501019, 12890779839215211399] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16043835545153753397, 13306614619515314346] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5175550209240630182, 13722449598103965133] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9882590501651124515, 14138284774981352864] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11471343396692572667, 14554120150147666646] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14685205964227903340, 14969955723603095585] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10811106740599271102, 15385791495347828788] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14573003394412590199, 15801627465382055361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8791660023797004246, 16217463633705964412] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18171632969653911267, 16633300000319745047] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17067559965542718291, 17049136565223586375] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3271145950975254655, 17464973328417677504] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16457916663604224679, 17880810289902207540] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9060019641757941719, 18296647449677365594] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15366837240030067019, 9356242403871670386] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12722498768585930587, 9564161182050161093] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7968726095728354358, 9772080059374249472] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14972441032367477516, 9979999035844030077] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13202272123030216296, 10187918111459597464] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3068791626307800075, 10395837286221046188] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5924520274185999979, 10603756560128470803] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8723699810258050064, 10811675933181965865] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [915785896496673995, 11019595405381625930] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11338941020037459217, 11227514976727545552] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15986318884006717301, 11435434647219819288] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11793045461746656378, 11643354416858541694] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16636223756213694679, 11851274285643807325] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13994706338259466821, 12059194253575710738] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8289332327180487429, 12267114320654346489] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6436188076440955959, 12475034486879809134] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17846611933116460830, 12682954752252193229] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17533710849929928059, 12890875116771593332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1452597365846675743, 13098795580438104000] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4947138439261713096, 13306716143251819788] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10516239838941077627, 13514636805212835254] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3154083124650933098, 13722557566321244956] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7243618554088463769, 13930478426577143450] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12769593547566806861, 14138399385980625294] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12212045594968642688, 14346320444531785046] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [546307015292029530, 14554241602230717264] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12136497863626689777, 14762162859077516504] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10055066248465231190, 14970084215072277326] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15210001607249887263, 15178005670215094287] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14111119097415986313, 15385927224506061946] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14210296577123181646, 15593848877945274861] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7007991217450271837, 15801770630532827591] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4946732409439575685, 16009692482268814694] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4517638376314448956, 16217614433153330729] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4707165006836804258, 16425536483186470255] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6997110614966427617, 16633458632368327831] } },
        },
    ],
    step_4: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17229646160156559942, 13514425728780536720] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13736863168805354905, 13306511511584601828] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10057091146535547298, 13098597293614126303] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10418765298445327374, 12890683074869110139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [603575566229471030, 12682768855349553331] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3286698849307976926, 12474854635055455872] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4249822709987842291, 12266940413986817757] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7721377594591700048, 12059026192143638980] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17929792759748249467, 11851111969525919535] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2210008124973135205, 11643197746133659418] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1683938714926239276, 11435283521966858621] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2133266143444802010, 11227369297025517139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7786414908381610789, 11019455071309634966] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4425064244185879087, 10811540844819212097] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14724380343031883593, 10603626617554248525] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6019295986271188399, 10395712389514744246] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [984974986689936970, 10187798160700699253] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3849835893670627952, 9979883931112113540] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [395551993192097447, 9771969700748987102] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13297283528958156128, 9564055469611319932] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9889957333849813435, 9356141237699112026] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7250718470655587467, 18296454010024726755] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15910547742317279095, 17880625543102147960] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17322737157700732814, 17464797074630487657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1497363086143096705, 17048968604609745835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13784731738721703649, 16633140133039922480] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7301426578577622937, 16217311659921017583] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8951004984301589365, 15801483185253031131] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8743533807676658077, 15385654709035963113] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15135821594806823963, 14969826231269813517] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18137930438697882964, 14553997751954582332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7759920052966948241, 14138169271090269547] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10905335919261517943, 13722340788676875149] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17584232992421233294, 13306512304714399127] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17806663847896946366, 12890683819202841470] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1582678681750684622, 12474855332142202167] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14262557531784270313, 12059026843532481204] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8962857687862872090, 11643198353373678572] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12587110355300934094, 11227369861665794258] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15145356212604830805, 10811541368408828251] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6647633558891934818, 10395712873602780540] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13997466461309684617, 9979884377247651112] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8758144386487791044, 9564055879343439957] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17219629211881471451, 18296454759780294125] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7125011802459058320, 17464797757775544835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4145977496471108590, 16633140752672632020] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6749318413192407305, 15801483744471555657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13401821913119239357, 14969826733172315723] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4123526524259766963, 14138169718774912196] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14274698236972165214, 13306512701279345051] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5428621987997689853, 12474855680685614267] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12945554250137019292, 11643198656993719819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16845514516283322390, 10811541630203661685] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15595261594260394002, 9979884600315439842] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15323099066226064911, 18296455134658108534] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1468999319923488887, 16633141062489009873] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5008457086295796619, 14969826984123583654] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4428207837048203033, 13306512899561829832] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15108465673746465938, 11643198808803748360] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15535947032978537740, 9979884711849339193] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5288205814966156935, 16633141217397204570] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2072981766008179509, 13306512998703075177] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15293085834324236342, 9979884767616290115] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3843749505235556843, 13306513048273698588] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7772138200665665732, 13306513073059010478] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3268276345045837995, 13306513122629634628] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13282807937944799998, 13306513147414946887] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [14382882906752440780, 9979884879150194452] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2504659119631890303, 13306513196985571776] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4810137083890236318, 16633141527213605506] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13716312100181723620, 9979884934917147867] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [1359235305085188376, 11643199112423821278] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5293999039613833422, 13306513296126823030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10140541483158154419, 14969827486026153170] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [518810332669618360, 16633141682121811745] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16388995023789460244, 18296455884413798799] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11962159107440981794, 9979885046451057190] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [13095750114645955971, 10811542153793379267] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3905263417108037933, 11643199264233865654] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4370812767770780608, 12474856377772516373] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [16025772604649096445, 13306513494409331447] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3510033977119776706, 14138170614144310901] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5250468988178872076, 14969827736977454756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4333722278474902261, 15801484862908763036] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2293187321147133367, 16633141991938235764] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [662262348116097187, 17464799124065872963] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [974350350083662124, 18296456259291674656] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2381429538266552045, 9564056698807820433] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6780600517864588715, 9979885269518885808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5228024710504317102, 10395713841779033465] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7713785165954474979, 10811542415588263415] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [5781223239665094082, 11227370990946575670] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9420426740186638801, 11643199567853970241] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10174741781750938399, 12059028146310447140] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18034260931690325705, 12474856726316006378] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6095590989309017717, 12890685307870647968] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [2795573354430909141, 13306513890974371920] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18124307732561401381, 13722342475627178245] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6731663987468334762, 14138171061829066957] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15501234730858436918, 14553999649580038065] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17529638658991393698, 14969828238880091582] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4360240921227642705, 15385656829729227520] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4429897193737960366, 15801485422127445889] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [9281977384665290926, 16217314016074746701] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [10459853781543885135, 16633142611571129968] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17953645125008887316, 17048971208616595701] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4859984387667715978, 17464799807211143913] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [18062483216357408967, 17880628407354774613] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [12211035268758694372, 18296457009047487815] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17094628475245771074, 9356142806144641764] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [876779265300290087, 9564057108540080884] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [17787268734163529402, 9771971411710061270] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8257560322039823765, 9979885715654582931] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [4952839027377078804, 10187800020373645871] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3644802890899927448, 10395714325867250096] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [105151143028850883, 10603628632135395612] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8552328277589747897, 10811542939178082424] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6311291830685297763, 11019457246995310539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [7600488675533184426, 11227371555587079962] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8191622801337459383, 11435285864953390699] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3856399386998111033, 11643200175094242756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [8813268874820634014, 11851114486009636138] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [387194749387392085, 12059028797699570852] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [11243373906105393937, 12266943110164046902] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [260028135239449604, 12474857423403064296] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [102356711588601121, 12682771737416623038] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [6542071952228830558, 12890686052204723134] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [15350887363932180976, 13098600367767364590] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { data: [3853773569457222541, 13306514684104547413] } },
        },
    ],
}));

/// > P = fpminimax(log2(1 + x)/x, 3, [|128...|], [-0x1.0002143p-29 , 0x1p-29]);
/// > P;
/// > dirtyinfnorm(log2(1 + x)/x - P, [-0x1.0002143p-29 , 0x1p-29]);
/// 0x1.27ad5...p-121
pub static BIG_COEFFS: rt::Const<[DyadicFloat<128, 2>; 4]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [4525262841340935116, 13306513097845580259] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [17165934893981060017, 17742017463792430025] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13729222160112298709, 13306513097844322491] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -127,
        mantissa: BigInt::<128, 2> { val: array::<2> { data: [13729222160132423231, 13306513097844322491] } },
    },
]);

/// Reuse the output of the fast pass range reduction.
/// -2^-8 <= m_x < 2^-7
#[inline]
pub unsafe fn log2_accurate(e_x: i32, index: i32, m_x: f64) -> f64 {
    rt::local!(DyadicFloat<128, 2>, sum = DyadicFloat::<128, 2>::construct_from_value::<f32, { BigInt::<128, 2>::WORD_COUNT }, { FPType::IEEE754_Binary32 as i32 }, u32, { <FPStorage<{ FPType::IEEE754_Binary32 as i32 }>>::EXP_BIAS }, { FPLayoutIEEE754Binary32::FRACTION_LEN }, 0>(e_x as f32));
    *sum = quick_add_128(
        *sum,
        *(&raw const (*LOG2_TABLE.p()).step_1 as *const DyadicFloat<128, 2>).offset(index as isize),
    );
    let v_f128 = log_range_reduction(m_x, LOG2_TABLE.p(), sum);
    // Polynomial approximation
    let mut p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v_f128,
        &raw const (*BIG_COEFFS.p())[0],
    );
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v_f128,
        &quick_add_128(p, (*BIG_COEFFS.p())[1]),
    );
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v_f128,
        &quick_add_128(p, (*BIG_COEFFS.p())[2]),
    );
    p = quick_mul::<_, _, { BigInt::<128, 2>::WORD_COUNT }, 128, 128>(
        &raw const v_f128,
        &quick_add_128(p, (*BIG_COEFFS.p())[3]),
    );
    let r = quick_add_128(*sum, p);
    DyadicFloat::to_value(&raw const r)
}

#[inline]
pub unsafe fn log2(x: f64) -> f64 {
    let mut xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x);
    let mut x_u = xbits.base.uintval();
    let mut x_e = -FPStorage::<{ FPType::IEEE754_Binary64 as i32 }, usize>::EXP_BIAS;
    if eq_fp_rep_impl(xbits.base, FPRepSemIEEE754Binary64::one(Sign::POS).base) {
        // log2(1.0) = +0.0
        return 0.0;
    }
    if xbits.base.uintval() < FPRepSemIEEE754Binary64::min_normal(Sign::POS).base.uintval()
        || xbits.base.uintval() > FPRepSemIEEE754Binary64::max_normal(Sign::POS).base.uintval()
    {
        if x == 0.0 {
            // return -Inf and raise FE_DIVBYZERO.
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPRepSemIEEE754Binary64::inf(
                Sign::NEG,
            ));
        }
        if xbits.base.is_neg() && !xbits.base.base.is_nan() {
            return FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(
                &FPRepSemIEEE754Binary64::quiet_nan(Sign::POS, 0),
            );
        }
        if xbits.base.is_inf_or_nan() {
            return x;
        }
        // Normalize denormal inputs.
        xbits = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::new(x * 4503599627370496.0);
        x_e = x_e.wrapping_sub(52);
        x_u = xbits.base.uintval();
    }
    // log2(x) = log2(2^x_e * x_m)
    //         = x_e + log2(x_m)
    // Range reduction for log2(x_m):
    // For each x_m, we would like to find r such that:
    //   -2^-8 <= r * x_m - 1 < 2^-7
    let shifted = (x_u >> 45) as i32;
    let index = shifted & 0x7F;
    let r = *(RD.p() as *const f64).offset(index as isize);
    // Add unbiased exponent. Add an extra 1 if the 8 leading fractional bits are
    // all 1's.
    x_e = x_e.wrapping_add(((x_u as u64).wrapping_add(1 << 45) >> 52) as i32);
    let e_x = x_e as f64;
    // Set m = 1.mantissa.
    let x_m = (x_u & 0x000F_FFFF_FFFF_FFFF) | 0x3FF0_0000_0000_0000;
    let m = FPBits::<f64, { FPType::IEEE754_Binary64 as i32 }, usize>::get_val(&FPBits::<
        f64,
        { FPType::IEEE754_Binary64 as i32 },
        usize,
    >::from_usize(x_m));
    // Perform exact range reduction

    let u = multiply_add(r, m, -1.0); // exact
    // Exact sum:
    //   r1.hi + r1.lo = e_x * log(2)_hi - log(r)_hi + u
    let mut r1 = exact_add_fast2_sum((*(LOG_R1.p() as *const NumberPair).offset(index as isize)).hi, u);
    // Error of u_sq = ulp(u^2);
    let u_sq = u * u;
    // Degree-7 minimax polynomial
    let p0 = multiply_add(u, (*LOG_COEFFS.p())[1], (*LOG_COEFFS.p())[0]);
    let p1 = multiply_add(u, (*LOG_COEFFS.p())[3], (*LOG_COEFFS.p())[2]);
    let p2 = multiply_add(u, (*LOG_COEFFS.p())[5], (*LOG_COEFFS.p())[4]);
    let p = polyeval_f64_with_f64_with_3_args(
        u_sq,
        (*(LOG_R1.p() as *const NumberPair).offset(index as isize)).lo,
        p0,
        p1,
        p2,
    );
    r1.lo += p;
    // Quick double-double multiplication:
    //   r2.hi + r2.lo ~ r1 * log2(e),
    // with error bounded by:
    //   4*ulp( ulp(r2.hi) )
    let r2 = quick_mult_number_pair(r1, LOG2_E);
    let mut r3 = exact_add_fast2_sum(e_x, r2.hi);
    r3.lo += r2.lo;
    // Total error is bounded by ~ C * ulp(u^2).
    let err = u_sq * P_ERR;
    // Lower bound from the result
    let left = r3.hi + (r3.lo - err);
    // Upper bound from the result
    let right = r3.hi + (r3.lo + err);
    // Ziv's test if fast pass is accurate enough.
    if left == right {
        return left;
    }
    log2_accurate(x_e, index, u)
}

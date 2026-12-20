//===-- Double-precision log10(x) function --------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log10.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPRepSem_2_FPBits_f64, FPStorage, op_eq_FPRepImpl_2_FPBits_f64,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_f64_f64_f64_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::{exact_add_1_f64, quick_mult_27};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul_128};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{
    LOG_2_HI, LOG_2_LO, LOG_COEFFS, LOG_R_DD, RD,
};
use crate::third_party::llvm_libc::src::src::__support::math::log_range_reduction::{LogRR, log_range_reduction};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub const LOG10_E: NumberPair_f64 = NumberPair_f64 { lo: 1.098319650216765e-17, hi: 0.4342944819032518 };

pub const HI_ERR: f64 = 2.5849394142282115e-26;

pub const P_ERR: f64 = 4.440892098500626e-16;

pub static LOG10_2: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -129,
    mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10342896614695014776, 11106046577046714264] } },
});

pub static LOG10_TABLE: rt::Aligned<rt::Align16<()>, rt::Const<LogRR>> = rt::Aligned::new(rt::Const::new(LogRR {
    step_1: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7327138133984587731, 16085554655001450603] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12176481631489582005, 16149134582015499286] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7759727508394989104, 12160042502714654387] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18171645074979501838, 16278333127806551269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15891542385616106370, 10214985299311554548] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9706803823578176307, 12307749681229582420] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6846397501141086365, 14417738655026256811] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6434009661544630556, 16545238110925937483] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2458681333885538379, 17615645566353954014] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7539267975169610185, 9884981277974621705] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1206002577215417161, 10971268343400490970] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16358176099026982651, 11517883698681769157] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14873557484870388861, 12618157463512066269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11250379420662295190, 13727957526631070298] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8441866938506789801, 14286481750464111217] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3257342583543878140, 15410884632050466408] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16921155600382720802, 15976806551598344853] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16276252735598458276, 17116201667736347030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4097220975820662280, 17689719879838062893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4309329012497938125, 9422256217084640799] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4999928731337511590, 9712916820855868877] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8653769815686488090, 10298222745267959306] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3492052974530585011, 10592892474843992424] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7801533355392516067, 11186327763571446851] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10279381540954364038, 11485118762932454281] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10816641802514758068, 12086912417131230882] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [299000980934934858, 12389941602376472527] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5134942764757998873, 12694410361599657886] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17862027324558315540, 13307721771833089388] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10178071611767783187, 13616592505939172092] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17576921058315584933, 13926958987931067777] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6903311298234627935, 14552237638098877534] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6351533073379647761, 14867179565624206650] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7129231607595468971, 15183676768233207671] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5196480180649272889, 15501744682993998525] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12899944105817139492, 15821398977955173551] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9552810632774147181, 16465530563479505820] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [580629217355816180, 16790040387310183731] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16276252735598458276, 17116201667736347030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14858843721517085275, 17444031299564573759] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6749603024058838989, 17773546438191996861] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2009265536585453733, 18437703192847326124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1777285923139059147, 9386190235904383475] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12378115642705658816, 9554407297463835837] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14067284369952093040, 9723512052111647414] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2807725214117196289, 9893513918408043619] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7453211816306684895, 10064422465611631020] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7904968108513180611, 10236247416911572516] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14789780699121262550, 10408998652746884378] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5318819424978915796, 10582686214215688451] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11441355283094774713, 10757320306577360864] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3776704809323996531, 10932911302850631452] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [370016780292715486, 11109469747510805846] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8726413003626887542, 11287006360289405247] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4046186919612503862, 11465532040079647366] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6073864841470784153, 11645057868951326277] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13724543565288247630, 11825595116278789255] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5006188935482097794, 12007155242985855315] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10519035236808184315, 12189749905911673533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9334708157937711986, 12373390962301679629] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11892933399671059378, 12558090474427977039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6406991247509600032, 12743860714343644302] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5431184556569200804, 12930714168775654309] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11403219503546498846, 13118663544161283357] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11403219503546498846, 13118663544161283357] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17862027324558315540, 13307721771833089388] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14297067989047117243, 13497902013357749819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11807486347862111819, 13689217666034270463] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18434118842758896729, 13881682368557308766] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12727969170816258469, 14075310006851597500] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12727969170816258469, 14075310006851597500] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12444231222444540174, 14270114720083709785] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4857426447349714178, 14466110906857673531] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1779481917490429530, 14663313231601223719] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [164510572023754557, 14861736631149775209] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8956196622721911745, 15061396321535507652] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8956196622721911745, 15061396321535507652] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6412953669550105901, 15262307804989278503] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7730919399607541520, 15464486877163420893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16635558403084554336, 15667949634583841228] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16635558403084554336, 15667949634583841228] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9935646430571884636, 15872712482340207756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15856531962942365490, 16078792142023417106] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18298624156236488171, 16286205659919942072] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18298624156236488171, 16286205659919942072] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4456288417410040834, 16494970415473101829] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5660968175664225007, 16705104130021756714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5660968175664225007, 16705104130021756714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8472363443890369946, 16916624875827414964] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16677976858056072421, 17129551085401249837] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16677976858056072421, 17129551085401249837] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14463960630055950940, 17343901561143063975] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8072633232079828741, 17559695485304805255] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8072633232079828741, 17559695485304805255] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9142759136091956004, 17776952430291836577] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17146698258065916960, 17995692369315792880] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17146698258065916960, 17995692369315792880] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17286272012366896865, 18215935687413524219] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2009265536585453733, 18437703192847326124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2009265536585453733, 18437703192847326124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16191973335735403590, 9330508064451200004] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8176383306161319769, 9442948093049134794] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8176383306161319769, 9442948093049134794] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11129551028059737386, 9556182757415853340] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11129551028059737386, 9556182757415853340] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1900943884883375253, 9670223369234797205] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8204392758582802007, 9785081483455540248] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8204392758582802007, 9785081483455540248] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12385098133490597140, 9900768905319675756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12385098133490597140, 9900768905319675756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15172216867837641652, 10017297697642197009] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2343036018252532519, 10134680188359602117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2343036018252532519, 10134680188359602117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14088894922814583012, 10252928978356534154] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14088894922814583012, 10252928978356534154] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15751386294138357469, 10372056949583382364] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15751386294138357469, 10372056949583382364] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [253329661354531884, 10492077273477921736] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [253329661354531884, 10492077273477921736] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12228782888742188138, 10613003419704759188] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12228782888742188138, 10613003419704759188] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [616198289885558773, 10734849165227087525] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [616198289885558773, 10734849165227087525] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8943605142500534758, 10857628603726026173] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8943605142500534758, 10857628603726026173] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3705812007901163449, 10981356155383653682] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
    ],
    step_2: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9159442045557019419, 16053769784848645169] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7177323870009472199, 15804386409533856134] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [383129443764951243, 15554987871139706834] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13058198773200682247, 15305574167822185365] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8119758669471424305, 15056145297736943425] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [922474434281295042, 14806701259039296226] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6580284362711809976, 14557242049884222415] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5275790292295055403, 14307767668426363994] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17790756987653091631, 14058278112820026234] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14556391604478880461, 13808773381219177598] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8711372911369290065, 13559253471777449654] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1126069149343080682, 13309718382648136996] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17200449622413871597, 13060168111984197160] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14074593198355514107, 12810602657938250547] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8739763112264808715, 12561022018662580334] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2774766298161929948, 12311426192309132396] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17302078350652740531, 12061815177029515222] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16802637009467074933, 11812188970974999837] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16937041051886535136, 11562547572296519714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17729862835745215126, 11250474456503485347] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1322960586737697163, 11000798867658686120] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9120778591609525621, 10751108080178123751] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13774065179873968723, 10501402092211296214] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7308174201834063034, 10251680901907363501] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13825255356018704404, 10001944507415147539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9510466538363963706, 9752192906883132112] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8196456358139920844, 9502426098459462774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17338042682345254770, 9252644080291946769] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5494997460879417896, 18005693701056105901] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [881716338445754532, 17506068814629823386] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13320377117116598167, 17006413497598629631] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11566346676074444781, 16506727746255430995] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13985249038412413461, 16007011556892456389] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13390816720108753801, 15507264925801257115] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11635646147757105652, 15007487849272706699] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16380565483133550554, 14507680323597000726] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [42275637742174914, 14007842345063656677] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5386365852890154254, 13507973909961513758] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10383738791090507261, 13008075014578732742] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13498707330402710087, 12508145655202795799] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7367029938912698363, 12008185828120506332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6884241351743084882, 11508195529617988810] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2576729948592313563, 11008174755980688605] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5275918264044287518, 10508123503493371824] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16074509590937305361, 10008041768440125145] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13798180523763283132, 9507929547104355652] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12218477918943874385, 18015573671537581333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11782652381131563458, 17015227261430955166] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13403596855134822463, 16014819856451567409] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6816613663682047207, 15014351449160792151] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5338005177482838398, 14013822032118642631] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9618563105611179123, 13013231597883770908] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6423174217874276650, 12012580139013467529] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2435859126880958973, 11011867648063661195] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [855840097194611412, 10011094117588918430] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7588604514545686448, 18020519080284886497] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7155351637435972242, 16018727816552153647] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18147229893693922232, 14016814429080594305] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11163792089122932373, 12014778902968437454] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10173749901878574148, 10012621223311184394] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9613507598816703425, 16020682750403216162] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12944120761734845325, 12015878687459504916] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15533424645842904324, 16021660455931727165] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1199703468515322402, 16022149368365840015] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17098594271896288735, 16023127312601095851] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3639455536767561364, 16023616344413168218] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17385705296934876526, 12018079062021618685] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9971110134612476889, 16024594527453533299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14081497179049943774, 10015677299182976124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6642377107486008294, 12019179652313984932] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10252815062910909375, 14022804338057075919] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2376363983231120948, 16026551371352268284] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [765900943671259514, 18030420767142318243] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9644192533854821100, 10017206270186359850] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13757971070515321464, 11019263352995852459] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12382560304791283446, 12021381639475122592] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3612385453104867602, 13023561137101025740] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6320685131188952857, 14025801853351787575] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1377751028460661819, 15028103795707004288] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3882992999150561802, 16030466971647642920] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8157104134492057952, 17032891388656041700] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8409202518812023253, 18035377054215910379] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10646332781331384908, 9518961987906165282] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18281686551111237454, 10020266080465878028] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3260758243759227646, 10521600808531006593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1682437626056916737, 11022966175846150571] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4749338299937896945, 11524362186156596158] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11666131052970270032, 12025788843208316317] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9697326877904721870, 12527246150747970947] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10512065309070061720, 13028734112522907049] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13689046840015355756, 13530252732281158896] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8062421293645595385, 14031802013771448201] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10908979722536867841, 14533381960743184283] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15849789049919208415, 15034992576946464238] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15487313990009989398, 15536633866132073106] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6544653903361644688, 16038305832051484039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14400730907841913637, 16540008478456858468] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7894569051539243291, 17041741809101046276] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17993662272048584114, 17543505827737585960] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17604921993707532328, 18045300538120704806] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11848577487700076383, 9273562972002659526] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17176897390129425483, 9524491024573517030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1835210373362910899, 9775434428651072243] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1035683134402795989, 10026393186113817220] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4321721770974517776, 10277367298840588833] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18231704546451896550, 10528356768710568852] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [311854700957856424, 10779361597603284033] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14966565617563072502, 11030381787398606194] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2403798894540745977, 11281417339976752312] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4161632509898687468, 11469704087367852843] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17590861402919633648, 11720766529341251430] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6996739114238130012, 11971844339269851033] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1036213307829251499, 12222937519035163698] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7602413842937093372, 12474046070519047026] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6875395372786586106, 12725169995603704258] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [190993718904835112, 12976309296171684357] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4047507144140284931, 13227463974105882093] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7697122238689062400, 13478634031289538130] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5002724577276672352, 13729819469606239109] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8326549570166100056, 13981020290939917732] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7557361227156885958, 14232236497174852849] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3403543292527487505, 14483468090195669541] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4271814326087805237, 14734715071887339205] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5178486896951313971, 14985977444135179640] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4033679279568034952, 15237255208824855131] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18405167748561528301, 15488548367842376533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10528335423371161996, 15739856923074101360] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15710299237225279960, 15991180876406733863] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12959789658540128956, 16242520229727325122] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17458305627724481370, 16493874984923273126] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7491095783756021845, 16745245143882322862] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17879536005340268066, 16996630708492566395] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12533454492599625165, 17248031680642442960] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15738927155435614773, 17499448062220739040] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4119630243984793589, 17750879855116588457] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1993784991696932723, 18002327061219472452] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11191989874301916818, 18253789682419219774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16795267335025995682, 9252633860303003382] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [946466406814719124, 9378380588835178722] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3020737448587923416, 9504135027751571795] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11024492765297574381, 9629897177997792416] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5123966241643436116, 9755667040519624367] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13184459543348583117, 9849999499160914454] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12941849117448974489, 9975782860441381865] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1613960989983906870, 10101573936599263367] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11890936044449284555, 10227372728580995494] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10113565359734974854, 10353179237333188953] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2126904378943515054, 10478993463802628661] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10248513883217263874, 10604815408936273789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13585137163720138038, 10730645073681257808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17718599117994395344, 10856482458984888528] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13953343413557673950, 10982327565794648143] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12593137595198848695, 11108180395058193272] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2673082723951790473, 11234040947723355004] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4167713427099747236, 11359909224738138938] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9761092802702099085, 11485785227050725229] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [646432208384711596, 11611668955609468630] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17908581191697763463, 11737560411362898531] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12788315825797763932, 11863459595259719010] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10784092995836161409, 11989366508248808867] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17742293797288125604, 12115281151279221672] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18424182931375817960, 12241203525300185808] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12209441399592365099, 12367133631261104512] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12149385764104128480, 12493071470111555918] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7369963574146904837, 12619017042801293102] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13041687887639982959, 12713481298222061799] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10042155922192963114, 12839440407416418774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7432103952779928615, 12965407253062784873] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3387464817409827996, 13091381836111569582] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13647107160201047559, 13217364157513357531] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16869597320617497498, 13343354218218908540] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10914295787611064595, 13469352019179157659] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14026181454415969337, 13595357561345215211] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10924493611792229091, 13721370845668366838] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9815978319586099890, 13847391873100073541] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7418644360988060933, 13973420644591971725] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9570071423073138598, 14099457161095873241] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15186640227725986370, 14225501423563765430] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [467262891780838118, 14351553432947811167] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14022168128824558066, 14477613190200348899] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13991950027461638416, 14603680696273892697] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [559292865135626816, 14729755952121132292] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1131604475122820357, 14855838958694933119] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [428368860747303311, 14981929716948336364] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12987448451922464870, 15076502873251540861] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6449068075778039577, 15202607199238032463] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4333010149387055318, 15328719279525896299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3131221720476952740, 15454839115068832997] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1457114613988645392, 15580966706820719139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5330120113472088849, 15707102055735607304] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15259061752049056821, 15833245162767726112] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13571180913938723029, 15959396028871480268] } },
        },
    ],
    step_3: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6113606363228274835, 10013957950491233405] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14060726157106868892, 9888785833705602109] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9387436150811255982, 9763613657235488452] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2155722187015775425, 9638441421080835516] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [925671220598366928, 9513269125241586383] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12755468454098907277, 9388096769717684135] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6307906325751614440, 9262924354509071856] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8168204026954967207, 18275503759231385254] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17273036550967858547, 18025158690074979060] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5137921171391608839, 17774813501548811296] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7753612980616490071, 17524468193652768124] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2766796970441199481, 17274122766386735709] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1713802671441679203, 17023777219750600214] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13127110276359415613, 16773431553744247802] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5641856763476079650, 16523085768367564638] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [229550535941369378, 16272739863620436884] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14857833471410780527, 16022393839502750702] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9150242971669717875, 15772047696014392257] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13513414749339463620, 15521701433155247710] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9868582635763902, 15271355050925203225] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11485211102047478681, 15021008549324144962] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13994177471358298091, 14770661928351959085] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7481090100588522060, 14520315188008531756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7333108842956319256, 14269968328293749136] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7486737118115774989, 14019621349207497387] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17321304330219486125, 13769274250749662670] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6318727917419738425, 13518927032920131148] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14743972064741988894, 13268579695718788980] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6071089385010965928, 13018232239145522329] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14557167779115935710, 12767884663200217354] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16115116190619034709, 12517536967882760217] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2100635171155010272, 12267189153193037079] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16205699298398198242, 12016841219130934098] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6884598856920324661, 11766493165696337437] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11821374845806576741, 11516144992889133254] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10355860659486084909, 11265796700709207710] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15717396726772915967, 11015448289156446964] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1237848486507441784, 10765099758230737177] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11032065100279564190, 10514751107931964506] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12423921133204557235, 10264402338260015112] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6626775266618972032, 10014053449214775154] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10296720494796020205, 9763704440796130790] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [192346174228193989, 9513355313003968180] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5408452662572639096, 9263006065838173481] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11837906367265150812, 18025313398597265705] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12727688785131595579, 17524614426770464905] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16758169071353965494, 17023915216195716878] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2746431367811772720, 16523215766872793941] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17288436374861073458, 16022516078801468407] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8738313228579809418, 15521816151981512594] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11675788778467309125, 15021115986412698815] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17778967612054090802, 14520415582094799385] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12717808742870308784, 14019714939027586619] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13047602298386878821, 13519014057210832830] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10868725839381524133, 13018312936644310332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10720121047825258278, 12517611577327791438] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11132538193612891835, 12016909979261048461] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4628524674975769303, 11516208142443853714] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14615901706286287723, 11015506066875979508] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3154032489868232428, 10514803752557198157] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [81019272294410535, 10014101199487281971] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10779971516142343316, 9513398407666003261] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13911244806831238080, 18025390754186268679] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [842587341261812402, 17023984215536895033] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12410792003240670177, 16022577199383430203] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11315858840613114649, 15021169705725418811] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3581408103996482710, 14019761734562405476] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1661169179640078580, 13018353285893934816] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5992213595940014539, 12016944359719551449] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4994932103608958591, 11015534956038799993] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11966499903210340478, 10014125074851225064] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1034498934470757622, 18025429432312742559] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12055480051022855111, 16022607759907566506] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11489796332082115611, 14019785132486011201] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3584686493183123687, 12016961550047165872] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5447240801654555351, 10014137012590119745] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1854990103839519429, 16022623040227924093] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10363977965890716883, 12016970145235564000] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [440464718454766636, 16022630680402675318] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9788203993332212815, 16022634500493694047] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12231550088815796893, 16022642140683017753] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9229266464469888386, 16022645960781322735] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18344463309236453603, 12016987335661542354] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13755981890582989012, 16022653600985218969] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1907148552409415247, 10014160888181756392] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10941341331279016017, 12016995930899122686] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [909416530313935509, 14019831928645619157] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8891314111883572463, 16022668881422156593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3767532041337807050, 18025506789229645787] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7673190322464758332, 10014172826034498765] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2618409967956332687, 11015592734970561309] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7211229023196482107, 12017013121423465922] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7843822239967501268, 13018433985393668003] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2925618161251423794, 14019855326881622951] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2883322042481091777, 15021277145887786165] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11714194699136322600, 16022699442412613045] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8539331354394724857, 17024122216456558993] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2943916781675369953, 18025545468020079410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17488624113054229134, 9513484598551814848] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13789402868191610967, 10014196701853832629] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3969601985420754821, 10514909043916320749] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7633247375281821921, 11015621624739506909] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13499606843109239787, 11516334444323618812] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16296689697322263200, 12017047502668884161] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16761258210323757110, 12517760799775530659] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3192095005716753163, 13018474335643786010] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6790246740386538020, 13519188110273877916] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9425315196933654144, 14019902123666034082] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17422445039520190619, 14520616375820482212] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6222103053776538201, 15021330866737450012] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12613809976411882942, 15522045596417165185] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5608943440337406136, 16022760564859855438] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15567957951750532669, 16523475772065748475] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5073187835312782630, 17024191218035072004] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16502811284998223098, 17524906902768053729] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6010165161906868491, 18025622826264921359] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13995598596293443858, 9263169494262951299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16085146309741776787, 9513527694775612578] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14810491162803275369, 9763886014670558370] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9489489000500219532, 10014244453947902529] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2444463838895100701, 10264603012607758909] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17448957669481834759, 10514961690650241363] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7494015821333328595, 10765320488075463748] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2362145281486880990, 11015679404883539917] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16393600057119075859, 11266038441074583724] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11592898758862993742, 11516397596648709026] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8309294773815499671, 11766756871606029677] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11449805701462678357, 12017116265946659532] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10479219084457139357, 12267475779670712447] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16313586286828089043, 12517835412778302277] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5979996003657308084, 12768195165269542879] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14850300360445205494, 13018555037144548107] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7513912127975916972, 13268915028403431819] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6905018969129789572, 13519275139046307870] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2068868801194910751, 13769635369073290117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3502007747868714124, 14019995718484492416] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6258797722725490987, 14270356187280028624] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8398166233826220551, 14520716775460012598] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10983612114632512481, 14771077483024558195] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18083211254934213376, 15021438309973779272] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18322878258081125631, 15271799256307789687] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3333116245647493559, 15522160322026703298] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4642510735819705199, 15772521507130633961] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1444015005830796912, 16022882811619695535] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12828676191504138292, 16273244235494001877] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5551920649715265103, 16523605778753666847] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4714024131672444208, 16773967441398804302] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1526397145405834997, 17024329223429528101] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8651822907946728038, 17274691124845952102] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4864230855263138381, 17525053145648190165] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8835678668175924545, 17775415285836356148] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5349381708612159011, 18025777545410563911] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [639950971839024477, 18276139924370927313] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11196699408791359882, 9263251211358780106] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13756712166306636092, 9388432520225288235] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15624313788928816937, 9513613888785044973] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16702769512360687486, 9638795317038107250] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18397684679985899761, 9763976804984531996] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5170263534753035617, 9889158352624376142] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18324288379614260066, 10014339959957696616] } },
        },
    ],
    step_4: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16461123018855014574, 16272990074144003492] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12641203650715981668, 16022636410540114192] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16449477837376165017, 15772282746003585038] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10385394422356837734, 15521929080534416024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13841888964064222792, 15271575414132607142] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9318407440951265220, 15021221746798158386] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16207882546355817213, 14770868078531069748] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17009757393662410328, 14520514409331341222] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12670217737430888980, 14270160739198972801] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4135447899686837483, 14019807068133964478] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10798374843631110321, 13769453396136316245] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15158435952511155948, 13519099723206028096] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18161811250749650296, 13268746049343100024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2307935256525372192, 13018392374547532023] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5436473276611388477, 12768038698819324084] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10046856964117722964, 12517685022158476201] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17085260613329541556, 12267331344564988367] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9051113012288027665, 12016977666038860576] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5337329663919015719, 11766623986580092820] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6890080564904314961, 11516270306188685092] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14655534279391239721, 11265916624864637385] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11133113865283036458, 11015562942607949693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15715729095367517253, 10765209259418622008] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10902800162478832008, 10514855575296654324] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16087233974335653555, 10264501890242046633] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13768447858702949852, 10014148204254798929] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4892601784520617481, 9763794517334911205] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8852598361903460302, 9513440829482383453] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8147850621012513262, 9263087140697215667] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7449028466367351781, 18025466901958815680] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11504230948145830301, 17524759520657919929] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11906870226183833328, 17024052137491744068] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10549249047944781587, 16523344752460288083] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9323667295822550970, 16022637365563551960] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10122421987141429842, 15521929976801535685] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14837807274156076354, 15021222586174239244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6915370370341924127, 14520515193681662624] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6694143771523794413, 14019807799323805810] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16066413034747198553, 13519100403100668788] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [30972704568743663, 13018393005012251546] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15820334829022951260, 12517685605058554067] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9986544148817146791, 12016978203239576340] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2868618834426933097, 11516270799555318350] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14805574191257941259, 11015563394005780082] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10796190438517133059, 10514855986590961524] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11179477151470067977, 10014148577310862661] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17847696966602654042, 9513441166165483479] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10045987089532658648, 18025467506309647931] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4535479805742003034, 17024052676557768210] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4501636090674494333, 16022637843075327768] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13728958296740296027, 15021223005862326577] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17555198972499393380, 14019808164918764610] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1318104936371059658, 13018393320244641840] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5695649497762425600, 12016978471839958237] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16025568014811084333, 11015563619704713774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17645590115513660833, 10014148763838908424] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10233623469161004696, 18025467808485084319] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1340878374290289262, 16022638081831229903] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16181857968980695019, 14019808347716253544] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6985231594386467391, 12016978606140155189] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18213377499926819723, 10014148857102934780] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4189884212380492704, 16022638201209184528] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6184561484059735992, 12016978673290255166] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -156,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4416532072128288976, 16022638260898162730] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -157,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11148001486803255309, 16022638290742652053] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -157,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [953857741174027458, 16022638350431631145] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -156,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2475034495715327120, 16022638380276120913] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1694619653511351636, 12016978807590458122] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [307255788642106845, 16022638439965100894] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14027367419599088004, 10014149043630994441] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16453020290002080485, 12016978874740561100] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18308578000646274431, 14019808713311250479] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12025299433223371982, 16022638559343062634] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8481199003419807852, 18025468412835997620] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9277151293603684243, 10014149136895027746] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17337951723566905606, 11015564071102618153] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6191909079306741700, 12016979009040770060] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8948169599801953084, 13018393950709483493] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3375653033045662872, 14019808896108758481] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4136773004593200207, 15021223845238595051] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7447204796433530797, 16022638798098993231] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9522629420698893912, 17024053754689953049] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6578733619664887777, 18025468715011474533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6638976969730053284, 9513441839531778855] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12917994291323561285, 10014149323423101304] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11010898704111285780, 10514856809179704628] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17472289113227722327, 11015564296801588840] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11963279141460156196, 11516271786288753955] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11038473424086911520, 12016979277641199986] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12805735387748739140, 12517686770858926947] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15372931324158410921, 13018394265941934852] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16847930390100762434, 13519101762890223715] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15338604607432735659, 14019809261703793550] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8952828863083421673, 14520516762382644371] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14245224982763654958, 15021224264926776191] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10876929509837401248, 15521931769336189025] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15402570000160006686, 16022639275610882886] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7483288727240034053, 16523346783750857789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3673718977077511921, 17024054293756113747] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2081752827035322505, 17524761805626650774] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [815285219548795966, 18025469319362468884] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8214479017917652361, 9263088417481784045] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5068591900528049838, 9513442176214974204] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8470677100141607113, 9763795935880804925] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17474687818121098625, 10014149696479276215] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12687834614656077907, 10264503458010388082] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11610817629891553775, 10514857220474140532] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13297594362799356828, 10765210983870533572] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16802123744887712412, 11015564748199567209] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2731622066491710348, 11265918513461241451] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7033539271611532744, 11516272279655556303] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10315094515655165644, 11766626046782511773] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11630252460276626842, 12016979814842107868] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10032979199666435606, 12267333583834344595] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4577242260551634033, 12517687353759221961] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12763754675905360004, 12768041124616739972] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15199742763818213686, 13018394896406898636] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10939178348626933726, 13268748669129697960] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17482778760914418597, 13519102442785137950] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15437774616381093097, 13769456217373218614] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3858142036973584543, 14019809992893939959] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [244602650884744118, 14270163769347301991] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3651135445134564984, 14520517546733304717] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13131720839279755248, 14770871325051948144] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9293596611704207688, 15021225104303232280] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9637490120747675949, 15271578884487157131] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13217386083577141044, 15521932665603722704] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [640526576186832698, 15772286447652929007] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7854387328236457158, 16022640230634776045] } },
        },
    ],
}));

pub static BIG_COEFFS: rt::Const<[DyadicFloat<128, 2>; 4]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -131,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7567108188315734397, 16022638320588655015] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13304222162392854154, 10681758880391427705] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -130,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3844854378368489872, 16022638320587141525] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3844854378392706009, 16022638320587141525] } },
    },
]);

#[inline]
pub unsafe fn log10_accurate(e_x: i32, index: i32, m_x: f64) -> f64 {
    rt::local!(e_x_f128, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor_f32_0(e_x_f128, e_x as f32);
    let mut sum = quick_mul_128(LOG10_2.p(), e_x_f128);
    sum = quick_add_128(
        sum,
        *(&raw const (*LOG10_TABLE.p()).step_1 as *const DyadicFloat<128, 2>).offset(index as isize),
    );
    let v_f128 = log_range_reduction(m_x, LOG10_TABLE.p(), &raw mut sum);
    // Polynomial approximation
    let mut p = quick_mul_128(&raw const v_f128, &raw const (*BIG_COEFFS.p())[0]);
    p = quick_mul_128(&raw const v_f128, &quick_add_128(p, (*BIG_COEFFS.p())[1]));
    p = quick_mul_128(&raw const v_f128, &quick_add_128(p, (*BIG_COEFFS.p())[2]));
    p = quick_mul_128(&raw const v_f128, &quick_add_128(p, (*BIG_COEFFS.p())[3]));
    let r = quick_add_128(sum, p);
    DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(&raw const r)
}

#[inline]
pub unsafe fn log10(x: f64) -> f64 {
    let mut xbits = FPBits_f64::new_f64_0(x);
    let mut x_u = xbits.base.uintval();
    let mut x_e = -FPStorage::<2, usize>::internal_EXP_BIAS_a0991;
    if op_eq_FPRepImpl_2_FPBits_f64(xbits.base, FPRepSem_2_FPBits_f64::one(Sign::POS).base) {
        // log10(1.0) = +0.0
        return 0.0;
    }
    if xbits.base.uintval() < FPRepSem_2_FPBits_f64::min_normal(Sign::POS).base.uintval()
        || xbits.base.uintval() > FPRepSem_2_FPBits_f64::max_normal(Sign::POS).base.uintval()
    {
        if x == 0.0 {
            // return -Inf and raise FE_DIVBYZERO.
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::inf(Sign::NEG));
        }
        if xbits.base.is_neg() && !xbits.base.base.is_nan() {
            return FPBits_f64::get_val(&FPRepSem_2_FPBits_f64::quiet_nan(Sign::POS, 0));
        }
        if xbits.base.is_inf_or_nan() {
            return x;
        }
        // Normalize denormal inputs.
        xbits = FPBits_f64::new_f64_0(x * 4503599627370496.0);
        x_e = x_e.wrapping_sub(52);
        x_u = xbits.base.uintval();
    }
    // Range reduction for log10(x_m):
    // For each x_m, we would like to find r such that:
    //   -2^-8 <= r * x_m - 1 < 2^-7
    let shifted = (x_u >> 45) as i32;
    let index = shifted & 0x7F;
    let r = *(RD.p() as *const f64).offset(index as isize);
    // Add unbiased exponent. Add an extra 1 if the 8 leading fractional bits are
    // all 1's.
    x_e = x_e.wrapping_add(((x_u as u64).wrapping_add(1 << 45) >> 52) as i32);
    let e_x = x_e as f64;
    // hi is exact
    let hi = multiply_add(e_x, LOG_2_HI, (*(LOG_R_DD.p() as *const NumberPair_f64).offset(index as isize)).hi);
    // lo errors ~ e_x * LSB(LOG_2_LO) + LSB(LOG_R[index].lo) + rounding err
    //           <= 2 * (e_x * LSB(LOG_2_LO) + LSB(LOG_R[index].lo))
    let lo = multiply_add(e_x, LOG_2_LO, (*(LOG_R_DD.p() as *const NumberPair_f64).offset(index as isize)).lo);
    // Set m = 1.mantissa.
    let x_m = (x_u & 0x000F_FFFF_FFFF_FFFF) | 0x3FF0_0000_0000_0000;
    let m = FPBits_f64::get_val(&FPBits_f64::new_usize_0(x_m));
    let u = multiply_add(r, m, -1.0);
    // Error of u_sq = ulp(u^2);
    let u_sq = u * u;
    // Degree-7 minimax polynomial
    let p0 = multiply_add(u, (*LOG_COEFFS.p())[1], (*LOG_COEFFS.p())[0]);
    let p1 = multiply_add(u, (*LOG_COEFFS.p())[3], (*LOG_COEFFS.p())[2]);
    let p2 = multiply_add(u, (*LOG_COEFFS.p())[5], (*LOG_COEFFS.p())[4]);
    let p = polyeval_f64_f64_f64_f64(u_sq, lo, p0, p1, p2);
    // Exact sum:
    //   r1.hi + r1.lo = e_x * log(2)_hi - log(r)_hi + u
    let mut r1 = exact_add_1_f64(hi, u);
    r1.lo += p;
    // Quick double-double multiplication:
    //   r2.hi + r2.lo ~ r1 * log10(e),
    // with error bounded by:
    //   4*ulp( ulp(r2.hi) )
    let r2 = quick_mult_27(r1, LOG10_E);
    // Technicallly error of r1.lo is bounded by:
    //    |hi|*ulp(log(2)_lo) + C*ulp(u^2)
    // To simplify the error computation a bit, we replace |hi|*ulp(log(2)_lo)
    // with the upper bound: 2^11 * ulp(log(2)_lo) = 2^-85.
    // Total error is bounded by ~ C * ulp(u^2) + 2^-85.
    let err = multiply_add(u_sq, P_ERR, HI_ERR);
    // Lower bound from the result
    let left = r2.hi + (r2.lo - err);
    // Upper bound from the result
    let right = r2.hi + (r2.lo + err);
    // Ziv's test if fast pass is accurate enough.
    if left == right {
        return left;
    }
    // Exact cases:
    if (x_u & 0x3FFFFF) == 0 {
        match x_u {
            4621819117588971520 => return 1.0,
            4636737291354636288 => return 2.0,
            4652007308841189376 => return 3.0,
            4666723172467343360 => return 4.0,
            4681608360884174848 => return 5.0,
            4696837146684686336 => return 6.0,
            4711630319722168320 => return 7.0,
            4726483295884279808 => return 8.0,
            4741671816366391296 => return 9.0,
            4756540486875873280 => return 10.0,
            4771362005757984768 => return 11.0,
            4786511204640096256 => return 12.0,
            4801453603149578240 => return 13.0,
            _ => {}
        }
    } else {
        match x_u {
            4816244402031689728 => return 14.0,
            4831355200913801216 => return 15.0,
            4846369599423283200 => return 16.0,
            4861130398305394688 => return 17.0,
            4876203697187506176 => return 18.0,
            4891288408196988160 => return 19.0,
            4906019910204099648 => return 20.0,
            4921056587992461136 => return 21.0,
            4936209963552724370 => return 22.0,
            _ => {}
        }
    }
    log10_accurate(x_e, index, u)
}

//===-- Double-precision log(x) function ----------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math/log.h

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::{
    FPBits_f64, FPRepSem_2_FPBits_f64, FPStorage, op_eq_FPRepImpl_2_FPBits_f64,
};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::PolyEval::polyeval_f64_f64_f64_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::exact_add_1_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, quick_add_128, quick_mul_128};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::big_int::BigInt;
use crate::third_party::llvm_libc::src::src::__support::math::common_constants::{
    LOG_2_HI, LOG_2_LO, LOG_COEFFS, LOG_R_DD, RD,
};
use crate::third_party::llvm_libc::src::src::__support::math::log_range_reduction::{LogRR, log_range_reduction};
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::sign::Sign;

pub const HI_ERR: f64 = 2.5849394142282115e-26;

pub const P_ERR: f64 = 8.881784197001252e-16;

pub static LOG_2: rt::Const<DyadicFloat<128, 2>> = rt::Const::new(DyadicFloat::<128, 2> {
    sign: Sign { is_negative: false },
    exponent: -128,
    mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14547668686819489455, 12786308645202655659] } },
});

pub static LOG_TABLE: rt::Aligned<rt::Align16<()>, rt::Const<LogRR>> = rt::Aligned::new(rt::Const::new(LogRR {
    step_1: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -134,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7362612970628610630, 9259589590286829894] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10507041815882747192, 9296189138325879375] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -133,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15735362421392743869, 13999766298462385244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13394741748010643207, 9370561799719625600] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5913251314163108200, 11760436437674052708] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13733557782425916429, 14169820472150727080] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -132,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16185761010153250822, 16599035050873740342] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2300459422758559896, 9524204658563757125] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12090341550465503571, 10140380721138316938] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10911442735390444043, 11380505267594797434] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1048084757231956174, 12631139469375724519] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7667232459316798177, 13260453653711882147] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16930472898880619706, 14527190638267221360] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12110511680930079605, 15804895179038056191] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1831473341248883986, 16447919954975071047] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4640652098949575488, 17742436611805216349] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -131,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13941970226130358764, 18393978299679976614] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11266334887985286942, 9852877702202384113] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9831694885999918272, 10183021323638886172] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7332100232270349444, 10847773353914781366] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4691162654327867144, 11182408740596920701] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12248503393583370679, 11856267088793110258] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14615020324987947744, 12195518152132290513] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3187473727328287352, 12878735776872517515] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3803215381363232734, 13222731627397242084] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11124769052790294788, 13915572176005500379] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12289032108223151920, 14264447418349412693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3193192562509791082, 14614980031484262676] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6869041863017260775, 15321080886767590265] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6388794960549506715, 15676681460774987065] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5573163394617117354, 16034004078174759031] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14205624870930473024, 16753882727596677824] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1284827263716045179, 17116473021335994794] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4251978184537183378, 17480853891686895761] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6111986743361759665, 17847043111230844663] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -130,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14559257092972197391, 18215058718475406316] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7124036905633554932, 9478321305926439835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1602413851996983070, 9665124176647100555] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11266334887985286942, 9852877702202384113] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17844693842480434074, 10041591608024734413] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5856858433521382812, 10231275769554577133] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16094655287693467986, 10613595130224743361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5354785402677244691, 10806250858599849210] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3233236294430652473, 10999917907766877573] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15598423896579292709, 11194606951370110822] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6558189584457041247, 11390328832927735210] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13484964925366918014, 11587094569455859981] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17768998006194798386, 11784915355189696561] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16498136086788555295, 11983802565405040502] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9323796315381572105, 12183767760343318128] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17811350010496707539, 12384822689243584246] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9067688375501273859, 12586979294484987189] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1787456261958433229, 12790249715843353052] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2834712088100944248, 12994646294865682643] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13695752969766300525, 13200181579366502578] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5322235180224194059, 13406868328050166537] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3385888299480756204, 13614719515263364221] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4030063703885597872, 13823748335882264431] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3689423953623966358, 14033968210338895215] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1880529438704071296, 14245392789791548702] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7533651095606670362, 14458035961444191397] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3278219240385807976, 14671911854020062838] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17235063909755049641, 14887034843394857057] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9195640107834307329, 15103419558395102789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9195640107834307329, 15103419558395102789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6869041863017260775, 15321080886767590265] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12504450694831335648, 15540033981325935418] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10863259314756135621, 15760294266280626834] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17584980311337609283, 15981877443759167579] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9216864578002625750, 16204799500523203712] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9216864578002625750, 16204799500523203712] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4516466463361123642, 16429076714889824546] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3480744111619545459, 16654725663864527375] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16836539703425341416, 16881763230493662127] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5733591722519439768, 17110206611444510185] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18187482960062538803, 17340073324821507238] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18187482960062538803, 17340073324821507238] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12433667777233839571, 17571381218227493551] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6505170732938346128, 17804148477079267316] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13222750224444116431, 18038393633187129074] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13222750224444116431, 18038393633187129074] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -129,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10305804182347322565, 18274135573608538494] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9930912839281934602, 9255696774893230219] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [219929555511732767, 9375093593491728244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [219929555511732767, 9375093593491728244] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2375361824724576441, 9495268247011541137] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16293917390858322098, 9616230936675340826] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16293917390858322098, 9616230936675340826] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [135114381573728504, 9737992065713113702] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2463769880235007532, 9860562244731223260] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2463769880235007532, 9860562244731223260] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3365922695277692973, 9983952297261044020] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13702995250182497701, 10108173265494422291] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13702995250182497701, 10108173265494422291] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13680495087839377464, 10233236416213563737] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11169137179212765799, 10359153246923310814] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11169137179212765799, 10359153246923310814] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11210050592391346865, 10485935492194156289] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16094655287693467986, 10613595130224743361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16094655287693467986, 10613595130224743361] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17567350372979277842, 10742144389633029781] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13695878556805902101, 10871595756485744198] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13695878556805902101, 10871595756485744198] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2103050399220478808, 11001961981576239286] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2103050399220478808, 11001961981576239286] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16522011220454979041, 11133256087961349647] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11697338267373510243, 11265491378768394818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11697338267373510243, 11265491378768394818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3485853764682744237, 11398681445284030745] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3485853764682744237, 11398681445284030745] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7460103218942251586, 11532840175337248963] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [828375223850597910, 11667981761989453435] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [828375223850597910, 11667981761989453435] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9464683687897206117, 11804120712545213002] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9464683687897206117, 11804120712545213002] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12640023747240583283, 11941271857897995144] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12640023747240583283, 11941271857897995144] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5275443057572480122, 12079450362225936855] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5275443057572480122, 12079450362225936855] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10062359495789532929, 12218671733053503896] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10062359495789532929, 12218671733053503896] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9216159771693084476, 12358951831695733505] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9216159771693084476, 12358951831695733505] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15422687964212972499, 12500306884102651185] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15422687964212972499, 12500306884102651185] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -128,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [463065227184862173, 12642753492122403100] } },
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
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11657272949759473872, 9241292748237679602] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11684004018927803860, 18195472275255172951] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14069081216484513961, 17908341596894737281] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8120734306565104196, 17621193459271055036] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2113456581838901680, 17334027860260741760] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12602646494287405099, 17046844797740025606] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4660021285947941586, 16759644269584747245] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16047811603292385017, 16472426273670359765] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4162942319787542432, 16185190807871928585] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6046816910478041951, 15897937870064131352] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2717957849121506130, 15610667458121257854] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4336143912458248280, 15323379569917209921] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5709713729578585658, 15036074203325501333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15060027043327149767, 14748751356219257724] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8468937667851764690, 14461411026471216490] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12923269444495528069, 14174053211953726690] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4361452351932756756, 13886677910538748957] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8103750644941760877, 13599285120097855398] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14284263717895428226, 13311874838502229504] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8279786153891455771, 12952587386327606692] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14117145293525969716, 12665137741848334119] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2160339858643036227, 12377670599292990520] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18187675120671781394, 12090185956531106701] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16698388089810461268, 11802683811431824358] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12830510541679463521, 11515164161863895974] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12385609418842471064, 11227627005695684728] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15108115348280955767, 10940072340795164400] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17432068458832852365, 10652500165029919276] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14695086894520802965, 10364910476267144053] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2819363336731293869, 10077303272373643744] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16352982912620616309, 9789678551215833581] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18403926899564023143, 9502036310659738926] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4356153453621633942, 18428753097141990341] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17946236151386244844, 17853398525629695279] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14575835509587705058, 17278008902512303006] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3964119277184233759, 16702584223518743350] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9100925852949494664, 16127124484377165440] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5726935845454398350, 15551629680814937519] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8318340393609930568, 14976099808558646749] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7427710030605414245, 14400534863334099024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16635089918543239042, 13824934840866318777] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7748001197721489529, 13249299736879548793] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10951118017691152958, 12673629547097250013] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10970347070316209679, 12097924267242101349] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8185799226301430195, 11522183893035999490] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4885588277010438806, 10946408420200058712] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8893784942859910464, 10370597844454610687] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17678645626218677167, 9794752161519204293] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2774934880794589753, 18437742734225210848] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9423026568325158954, 17285910913905593587] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15738209294255922160, 16134008853513955502] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15750181887456899604, 14982036544483128173] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13003305819777809158, 13829993978244375680] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12774278174156797216, 12677881146227394221] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12138339616446870839, 11525698039860311730] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6329974011235251612, 10373444650569687494] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4347879750226264739, 18442241939561023539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3384714827742935082, 16137453977832410801] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4007845770419371875, 13832525398797238871] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4582178941339088727, 11527456185296069488] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15997469940674221213, 18444492640332646533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17071817882858866226, 13833791572484557861] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8301195658835127634, 18445618265420290184] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9790227622988366708, 18446181146661574024] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -141,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4943152207653686373, 9223653523285256900] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5687826519406562507, 9223935032625376324] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -140,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16135069600667071572, 13836324847317421094] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11073194514978729619, 9224498120047117381] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7764735785215215796, 11530974622668792698] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10925431156627358461, 13837591948717769333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -139,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14349672155165698237, 16144350115391229693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17546508078234823141, 9225624569944753262] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6240624222998489692, 10379144519708041843] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3300952469894377512, 11532734915588798456] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6875156609094794139, 12686395766191917294] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13010519718663517089, 13840127080123869260] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1502468764847309882, 14993928865992702353] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16147276108683894130, 16147801132408042049] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -138,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7358340141148306496, 17301743887981091695] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13721325647377105795, 9227878570662316442] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11110866319556412243, 9804920450526512926] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6103923400052081679, 10381997587891104927] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8850111766843264894, 10959109987064851777] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2251633155865230882, 11536257652357302707] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17367488124882534110, 12113440588078797036] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6991918439115051571, 12690658798540464371] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15469569006470567578, 13267912288054224791] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17558470164729904541, 13845201060932789049] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16637050158719484490, 14422525121489658760] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14873951909842007455, 14999884474039126596] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2935006488938569653, 15577279122896276480] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6121251432307523686, 16154709072376983777] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2470953327383747654, 16732174326797915492] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7973940182307057179, 17309674890476530459] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -137,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15303994832553803392, 17887210767731079538] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3715319473413521194, 9232390981440302904] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4608610166997582061, 9521194240122472379] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14715875991111854866, 9810015162072362242] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1925684232537475691, 10098853749450682943] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8080981092257956918, 10387710004418541425] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1721702908742864052, 10676583929137441229] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8075959474643118067, 10965475525769282584] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18237900396811228430, 11254384796476362509] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9573858852547922487, 11543311743421374909] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3569997559466963892, 11832256368767410669] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13547705567674356904, 12121218674677957754] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11374155674786189424, 12410198663316901308] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5401944203117240621, 12699196336848523747] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8277085711579295485, 12988211697437504858] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17271827831689791607, 13204984826313046660] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13020048300416988568, 13494031144462361753] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15738529087515239666, 13783095155623954674] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16069093575988669691, 14072176861963996220] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15721606714753947708, 14361276265649055021] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16888339077306304038, 14650393368846097638] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12208512392167783819, 14939528173722488661] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12176716819610663541, 15228680682445990805] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17761681819821687841, 15517850897184765009] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12022579207740785638, 15807038820107370534] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7616548929113327092, 16096244453382765058] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2623697441966464195, 16385467799180304776] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10710467927591988042, 16674708859669744496] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18057632388907809780, 16963967637021237739] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14627060960317611690, 17253244133405336835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7533750881901243043, 17542538350992993020] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16523318046296001757, 17831850291955556534] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14661665966232280526, 18121179958464776722] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -136,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17151220055976324100, 18410527352692802127] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2339640571586587869, 9349946238406090296] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15893419434138614407, 9494637666497929676] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1874607125801040049, 9639337961708592572] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12929597235446406198, 9784047125124952143] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7697017067228185489, 9928765157834081398] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16779654239319984357, 10073492060923253236] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13845496474689530768, 10218227835479940502] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8366820538028342513, 10362972482591816031] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9509294852334076556, 10507726003346752699] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8745150362546930682, 10652488398832823473] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18084009815152093900, 10797259670138301458] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16347524929354130473, 10942039818351659949] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6402108379721549269, 11086828844561572477] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17329166079841157284, 11231626749856912858] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2155807628012553076, 11340231006383368811] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8909877526675331481, 11485044452698913160] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6479550198082784857, 11629866781095321490] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1633364185826094961, 11774697992662219130] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18400950703142706350, 11919538088489431928] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9608492155330743080, 12064387069666986305] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8500276822906181123, 12209244937285109296] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3937618134991903945, 12354111692434228606] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [343842913054957785, 12498987336204972656] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4141034134478372770, 12643871869688170633] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10465607136290029166, 12788765293974852540] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8609566002328210380, 12933667610156249245] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6187542847521395166, 13078578819323792529] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16689490535960306148, 13223498922569115136] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10419131634719675273, 13368427920984050825] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13285707186655172685, 13513365815660634414] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2960990792018111382, 13658312607691101835] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8230040555038024088, 13803268298167890178] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5707422252640522467, 13948232888183637746] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1300632296237882174, 14093206378831184100] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1272918374557442275, 14238188771203570110] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2032809405095402737, 14383180066394038005] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17097202023850866942, 14528180265496031421] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7831561534914171185, 14636936258672353409] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4549944917322655055, 14781952042251221214] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8699828836665016563, 14926976732749623455] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6225227037057846923, 15072010331261759490] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2953829522720050905, 15217052838882030319] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16278998242307699577, 15362104256705038634] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11782296406639402178, 15507164585825588872] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6157583824526851757, 15652233827338687259] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4395388474654182128, 15797311982339541863] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11035330860983287839, 15942399051923562643] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4806240343240086989, 16087495037186361500] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5781275636842093504, 16232599939223752323] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13687224320749319492, 16377713759131751042] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1835525857955729775, 16522836498006575678] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3568610088309066908, 16667968156944646388] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14520493944953452103, 16813108737042585520] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5839645475376199684, 16958258239397217662] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11480730965981265456, 17103416665105569687] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12864188055622482054, 17248584015264870809] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13181332993822096739, 17357465385215448082] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16087842691917154349, 17502648355804726690] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17453647517789128371, 17647840253863378443] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5970641688046182546, 17793041080489391766] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [973169505235553868, 17938250836780957657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12508157186790720467, 18083469523836469739] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1687958605286637545, 18228697142754524312] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -135,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7346715941907941261, 18373933694633920396] } },
        },
    ],
    step_3: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3984323652187744707, 11528995149335159898] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9182564611372316526, 11384885424250607706] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4419687224618757625, 11240775630451755830] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14761571240601566300, 11096665767938538740] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8204739191754422706, 10952555836710890909] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6356817538602032456, 10808445836768746807] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10649557076988591469, 10664335768112040905] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2338829640136594682, 10520225630740707675] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16291601095535988576, 10376115424654681586] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11858719531020393292, 10232005149853897111] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2002120472769184674, 10087894806338288720] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16401335439915749079, 9943784394107790882] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9219768278019220613, 9799673913162338070] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6678644450752526632, 9655563363501864753] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14823287373358399464, 9511452745126305401] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1076371040935731805, 9367342058035594486] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9836762345369861236, 18446462604459332952] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17520806795842474371, 18158240955416911684] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5015448432060952547, 17870019168943794109] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4013143544286126751, 17581797245039849165] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5854504749633436792, 17293575183704945792] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16868526617099045755, 17005352984938952929] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3032346850312918851, 16717130648741739517] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [651704133662140881, 16428908175113174493] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5680467093883888319, 16140685564053126796] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10614115851319088290, 15852462815561465365] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4489735423731248246, 15564239929638059139] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9779497277528662753, 15276016906282777055] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8603676436713584411, 14987793745495488052] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16517621181492081496, 14699570447276061067] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8724770157191756422, 14411347011624365039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12310366146549702442, 14123123438540268904] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14007729104889217844, 13834899728023641600] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15538481784957206687, 13546675880074352064] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15165799066907646637, 13258451894692269233] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7694401361978881939, 12970227771877262044] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2917292089864741477, 12682003511629199433] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7169007008650827038, 12393779113947950336] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4878863544735074956, 12105554578833383690] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13911186417570797558, 11817329906285368430] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11778324748427136601, 11529105096303773493] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9427621758810202879, 11240880148888467814] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14347920026611179341, 10952655064039320328] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12122810815948248987, 10664429841756199971] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3324115628121450724, 10376204482038975678] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3511879605132705064, 10087978984887516383] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6340876785771009610, 9799753350301691021] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2007347582810562371, 9511527578281368527] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9838216594095867651, 18446603337652835669] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15157368672970610800, 17870151243873415756] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16506839460672374538, 17293698875224215183] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3504196991192611428, 16717246231704971818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14190108302035732942, 16140793313315423526] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5901117725040665424, 15564340120055308176] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2843586282814225614, 14987886651924363633] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3859958126908870406, 14411432908922327763] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [875491418226301454, 13834978891048938432] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15791733281099166454, 13258524598303933504] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8252786241374444083, 12682070030687050846] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4772503548979993207, 12105615188198028321] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6500755615945027491, 11529160070836603793] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7670160896646444403, 10952704678602515126] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14042816768023698831, 10376249011495500183] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6016798188633566366, 9799793069515296828] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6379497526151969816, 18446673705323285845] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18037270654552710210, 17293760721868552657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3192725436020528172, 16140847188665869818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14877473748179471240, 14987933105714713048] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [54718474554567995, 13835018473014558072] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2533411927947159336, 12682103290564880609] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15394276873265836821, 11529187558365156380] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17883268287389984784, 10376271276414861106] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6163326164231268098, 18446708889426941013] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11152299654076805781, 16140874126520920596] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3419912813327490, 13835038264110612399] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4997367573433729143, 11529201302194967854] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6149815409730337880, 18446726481545876789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16141114809301493663, 13835048159686950901] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6148970986187120130, 18446735277622121809] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15372290246527103796, 18446739675664438612] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -148,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16909517160119725807, 9223374235878730410] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12297857529993075116, 9223376434904083116] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -147,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2306056754528937887, 13835067950896250890] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12298279743151600513, 9223380832958982842] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7303210588108756428, 11529228789985662332] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3419929120781442, 13835077846529212497] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -146,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13458142704411805675, 16140928002590681920] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12305035164783394348, 9223389629085559594] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [589445811163326482, 10376315806635786445] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15394277048028503491, 11529242533946545805] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3686333742156730841, 12682169811018361972] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [54718996393094472, 13835097637851759240] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16030396096332330571, 14988026014447261905] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3192726751902318339, 16140954940805394267] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -145,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [743450076106005647, 17293884416926680622] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12413122265946264481, 9223407221405822634] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6593261050109952603, 9799872509230406254] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4819447703202405939, 10376338071937353320] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17469997796736453574, 10952803909526925982] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6500761208350361206, 11529270021999386393] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14572343832496200875, 12105736409354996702] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17476168185516405435, 12682203071594019062] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16368206968975953115, 13258670008716715625] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [875508117059149942, 13835137220723348544] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4436440212545629501, 14411604707614179970] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12066985313141399115, 14988072469389472057] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15700984367517758401, 15564540506049486959] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14190150410253022497, 16141008817594486830] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13304081756805704919, 16717477404024733824] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7283531124809608507, 17293946265340490096] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -144,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15733906976529031018, 17870415401542017800] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14142527246398836268, 9223442406314789546] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2295634384058828850, 9511677249301718065] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10952630297733215470, 9799912229731925533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8411876314762488157, 10088147347605543030] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3324210733192919807, 10376382602922701634] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7799467271969892479, 10664617995683532423] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [512993521146955905, 10952853525888166477] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [492633834367925955, 11241089193536734874] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11778503705397852096, 11529324998629368693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4976252292088818437, 11817560941166199015] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9490789382618784857, 12105797021147356918] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2845827550941090805, 12394033238572973483] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2917609123054757355, 12682269593443179789] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12594680553614106869, 12970506085758106916] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1331154949973216462, 13258742715517885946] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15827183112212963402, 13546979482722647957] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14008263467540526932, 13835216387372524032] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12599201257766998281, 14123453429467645251] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13337138842286102031, 14411690609008142695] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [2971562295906854749, 14699927925994147446] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8604540227830609319, 14988165380425790584] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5457010010967417227, 15276402972303203192] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9102504748363637946, 15564640701626516351] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1680183576259314759, 15852878568395861144] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5681814556837694529, 16141116572611368652] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [10164804981314065621, 16429354714273169958] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7645696115297636622, 16717592993381396145] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12546913870459594618, 17005831409936178295] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5856543181378688204, 17294069963937647492] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8915310898369403060, 17582308655385934818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9629616090649455895, 17870547484281171357] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -143,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17811768865489881036, 18158786450623488192] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4919882372561769359, 9223512777206508204] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1222133779818108055, 9367632397824943544] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17130935985662850864, 9511752087167115657] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18353950778409640846, 9655871845233090087] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [9221928071134672500, 9799991672022932376] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14241965127025050519, 9944111567536708065] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4310533563606359515, 10088231531774482698] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7393947094073615765, 10232351564736321816] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [16294644457825017044, 10376471666422290962] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7097936793260868057, 10520591836832455680] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12958987231719026628, 10664712075966881511] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13422349754322699680, 10808832383825633999] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [8208948785931621329, 10952952760408778687] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17216082494262890502, 11097073205716381117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6730449794181468099, 11241193719748506834] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [108618089094056346, 11385314302505221380] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -142,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [3990050275255328041, 11529434953986590298] } },
        },
    ],
    step_4: [
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5535572005344973230, 9367486090791013163] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [4995993406531952094, 18446741874686645589] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17364209039997900575, 18158511566717523539] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11282407492101682996, 17870281257674660170] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5197435915719951918, 17582050947558055473] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17556139814463441953, 17293820636367709439] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11465130821548290332, 17005590324103622062] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5371251142053322032, 16717360010765793333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17721341331791370349, 16429129696354223243] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11622008076180597471, 16140899380868911786] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5520088632501779606, 15852669064309858953] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17862418608769627551, 15564438746677064735] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11755599742604107269, 15276208427970529126] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5646464343487725013, 14987978108190252117] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [17981843071636847897, 14699747787336233699] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11868332716873024477, 14411517465408473866] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5752760640880269864, 14123287142406972609] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18081952556076386310, 13835056818331729919] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [11962500304484283775, 13546826493182745790] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5841226299989265051, 13258596166960020213] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18164951307210346337, 12970365839663553179] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12040262220371577816, 12682135511293344682] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5913976505559328777, 12393905181849394713] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18232909979593608184, 12105674851331703263] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12103644588899385259, 11817444519740270326] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5972992851763874601, 11529214187075095893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18287765637207856758, 11240983853336179955] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12154539943856998807, 10952753518523522506] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6020123342199139472, 10664523182637123537] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18331321753455609701, 10376292845676983039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12194707228452553242, 10088062507643101006] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6057082389878211762, 9799832168535477429] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18365248211154245425, 9511601828354112299] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6004799516904555315, 18446742974198011221] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12170901634450118620, 17870282289540314706] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18335418531350510689, 17293821602735135039] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6051706739187253447, 16717360913782472205] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12213351712137114899, 16140900222682326186] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18373703384714750279, 15564439529434696967] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6086108392901307750, 14987978834039584533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12244142295273034100, 14411518136496988866] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18401145130743915891, 13835057436806909951] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6110453639694285158, 13258596734969347773] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12265633485099425102, 12682136030984302314] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18420014810272211245, 12105675324851773559] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6126924459991717124, 11529214616571761493] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12279918201631819989, 10952753906144266098] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18432316282903841954, 10376293193569287359] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6137435652985155690, 9799832478846825261] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6130900293586028638, 18446743523953759573] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18432828380292591587, 17293822085918901839] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12287269673240459108, 16140900643589077290] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6141063903640452835, 14987979196964285893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18441044205635003999, 13835057746044527615] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12293804895169400281, 12682136290829802426] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6146165912248997203, 11529214831320110293] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18444940599810464971, 10376293367515451183] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6146662891476519047, 18446743798831650133] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12296509418791425911, 16140900854042463818] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18446031590187492966, 13835057900663343359] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6148571093857957205, 11529214938694288693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6148633216263161992, 18446743936270599509] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [18446655013268498022, 13835057977972752959] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6148879506864638089, 18446744004990075221] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: true },
            exponent: -156,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6148910293190019209, 18446744039349813333] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: 0,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 0] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -155,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12297831581496296516, 9223372054034645034] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12297846974659183684, 9223372071214514346] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -154,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [89060442646118, 13835058132591575616] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12297970119963067460, 9223372105574253226] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6149258288625317205, 11529215153442653493] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [712483547539047, 13835058209900988672] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -153,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12299149346209716088, 16140901274949258826] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12298955282406720581, 9223372174293732010] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1803473995832526, 10376293715407802160] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6151663470387877208, 11529215260816839893] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12301853870040534498, 12682136810520845242] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [5699868482233966, 13835058364519818240] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6156765479440908027, 14987979922813758917] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12308389092586780555, 16140901485402667306] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -152,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13915694661120029, 17293823052286543440] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12306836582157272154, 9223372311732693674] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6160393730651025575, 9799833099469599533] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [14427792353643768, 10376293889353989312] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12315740565342669133, 10952754681385863026] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6170904925102757287, 11529215475565220693] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [26729266783035911, 12105676271892062328] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12330025284068499054, 12682137070366387946] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6187375748051401438, 13258597870988197565] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [45598949488617305, 13835058673757491200] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12351516477673034721, 14411519478674268866] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6211720999304949880, 14987980285738530581] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [73040700749425952, 15564441094950276360] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12382307066907687388, 16140901906309506218] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6246122660088514224, 16717362719816220173] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [111325562265600927, 17293823535470418240] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -151,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12424757153948950701, 17870284353272100434] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12369886983382910703, 9223372586610633386] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [81495878585163163, 9511602997658958636] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6240747011205172319, 9799833409781025973] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12400951558006475579, 10088063822976835406] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [115422345020887605, 10376294237246386944] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6277706068677179726, 10664524652589680593] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12441118853543794827, 10952755069006716362] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [158978473457526768, 11240985486497494260] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6324836572652199810, 11529215905062014293] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12492014223501383492, 11817446324700276470] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [213834147647072059, 12105676745412280800] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6383852937128363887, 12393907167198027289] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12555396612124176355, 12682137590057515946] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [281792842081925279, 12970368013990746780] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6456603166846204330, 13258598438997719797] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12633158554401499914, 13546828865078435006] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [364791622000870598, 13835059292232892416] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6545068857294626537, 14123289720461092033] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12727326176073044345, 14411520149763033866] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [464901143395046528, 14699750580138717924] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6651365194716880905, 14987981011588144213] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12840059193634835485, 15276211444111312742] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [584325653013917895, 15564441877708223520] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6777740956116534804, 15852672312378876553] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12973650914345206800, 16140902748123271850] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [725402988371247815, 16429133184941409420] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [6926578509263444551, 16717363622833289269] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13130528236230771360, 17005594061798911406] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [890604577751069663, 17293824501838275840] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [7100393812699727382, 17582054942951382577] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13313251648092393813, 17870285385138231626] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -150,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [1082535440213659054, 18158515828398822996] } },
        },
        DyadicFloat::<128, 2> {
            sign: Sign { is_negative: false },
            exponent: -149,
            mantissa: BigInt::<128, 2> { val: array::<2> { Data: [12874290244727642522, 9223373136366578346] } },
        },
    ],
}));

pub static BIG_COEFFS: rt::Const<[DyadicFloat<128, 2>; 3]> = rt::Const::new([
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [13086432359233706012, 9223372036855211792] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: false },
        exponent: -129,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [15998412918662745006, 12297829382473034429] } },
    },
    DyadicFloat::<128, 2> {
        sign: Sign { is_negative: true },
        exponent: -128,
        mantissa: BigInt::<128, 2> { val: array::<2> { Data: [0, 9223372036854775808] } },
    },
]);

#[inline]
pub unsafe fn log_accurate(e_x: i32, index: i32, m_x: f64) -> f64 {
    rt::local!(e_x_f128, DyadicFloat<128, 2>);
    DyadicFloat::<128, 2>::ctor_f32_0(e_x_f128, e_x as f32);
    let mut sum = quick_mul_128(LOG_2.p(), e_x_f128);
    sum =
        quick_add_128(sum, *(&raw const (*LOG_TABLE.p()).step_1 as *const DyadicFloat<128, 2>).offset(index as isize));
    let v_f128 = log_range_reduction(m_x, LOG_TABLE.p(), &raw mut sum);
    sum = quick_add_128(sum, v_f128);
    // Polynomial approximation
    let mut p = quick_mul_128(&raw const v_f128, &raw const (*BIG_COEFFS.p())[0]);
    p = quick_mul_128(&raw const v_f128, &quick_add_128(p, (*BIG_COEFFS.p())[1]));
    p = quick_mul_128(&raw const v_f128, &quick_add_128(p, (*BIG_COEFFS.p())[2]));
    p = quick_mul_128(&raw const v_f128, &raw const p);
    let r = quick_add_128(sum, p);
    DyadicFloat::<128, 2>::fputil_to_f64_f64_void_const_496_c8e2d(&raw const r)
}

#[inline]
pub unsafe fn log(x: f64) -> f64 {
    let mut xbits = FPBits_f64::new_f64_0(x);
    let mut x_u = xbits.base.uintval();
    let mut x_e = -FPStorage::<2, usize>::internal_EXP_BIAS_a0991;
    if op_eq_FPRepImpl_2_FPBits_f64(xbits.base, FPRepSem_2_FPBits_f64::one(Sign::POS).base) {
        // log(1.0) = +0.0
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
    // Range reduction for log(x_m):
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
    // Exact sum:
    //   r1.hi + r1.lo = e_x * log(2)_hi - log(r)_hi + u
    let r1 = exact_add_1_f64(hi, u);
    // Error of u_sq = ulp(u^2);
    let u_sq = u * u;
    // Total error is bounded by ~ C * ulp(u^2).
    // Degree-7 minimax polynomial
    let p0 = multiply_add(u, (*LOG_COEFFS.p())[1], (*LOG_COEFFS.p())[0]);
    let p1 = multiply_add(u, (*LOG_COEFFS.p())[3], (*LOG_COEFFS.p())[2]);
    let p2 = multiply_add(u, (*LOG_COEFFS.p())[5], (*LOG_COEFFS.p())[4]);
    let p = polyeval_f64_f64_f64_f64(u_sq, lo + r1.lo, p0, p1, p2);
    // Technicallly error of r1.lo is bounded by:
    //    hi*ulp(log(2)_lo) + C*ulp(u^2)
    // To simplify the error computation a bit, we replace |hi|*ulp(log(2)_lo)
    // with the upper bound: 2^11 * ulp(log(2)_lo) = 2^-85.
    // Total error is bounded by ~ C * ulp(u^2) + 2^-85.
    let err = multiply_add(u_sq, P_ERR, HI_ERR);
    // Lower bound from the result
    let left = r1.hi + (p - err);
    // Upper bound from the result
    let right = r1.hi + (p + err);
    // Ziv's test if fast pass is accurate enough.
    if left == right {
        return left;
    }
    log_accurate(x_e, index, u)
}

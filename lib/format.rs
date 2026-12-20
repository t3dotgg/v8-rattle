// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE
//
// See Terms of Use <https://www.unicode.org/copyright.html>
// for definitions of Unicode Inc.'s Data Files and Software.
//
// NOTICE TO USER: Carefully read the following legal agreement.
// BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
// DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
// YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
// TERMS AND CONDITIONS OF THIS AGREEMENT.
// IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
// THE DATA FILES OR SOFTWARE.
//
// COPYRIGHT AND PERMISSION NOTICE
//
// Copyright (c) 1991-2022 Unicode, Inc. All rights reserved.
// Distributed under the Terms of Use in https://www.unicode.org/copyright.html.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of the Unicode data files and any associated documentation
// (the "Data Files") or Unicode software and any associated documentation
// (the "Software") to deal in the Data Files or Software
// without restriction, including without limitation the rights to use,
// copy, modify, merge, publish, distribute, and/or sell copies of
// the Data Files or Software, and to permit persons to whom the Data Files
// or Software are furnished to do so, provided that either
// (a) this copyright and permission notice appear with all copies
// of the Data Files or Software, or
// (b) this copyright and permission notice appear in associated
// Documentation.
//
// THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
// ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
// WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT OF THIRD PARTY RIGHTS.
// IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
// NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
// DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
// DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
// TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
// PERFORMANCE OF THE DATA FILES OR SOFTWARE.
//
// Except as contained in this notice, the name of a copyright holder
// shall not be used in advertising or otherwise to promote the sale,
// use or other dealings in these Data Files or Software without prior
// written authorization of the copyright holder.
//
// From third_party/libc++/src/include/__format/buffer.h, third_party/libc++/src/include/__format/extended_grapheme_cluster_table.h, third_party/libc++/src/include/__format/format_arg.h, third_party/libc++/src/include/__format/format_arg_store.h, third_party/libc++/src/include/__format/format_args.h, third_party/libc++/src/include/__format/format_error.h, third_party/libc++/src/include/__format/format_functions.h, third_party/libc++/src/include/__format/format_string.h, third_party/libc++/src/include/__format/formatter_char.h, third_party/libc++/src/include/__format/formatter_floating_point.h, third_party/libc++/src/include/__format/formatter_integer.h, third_party/libc++/src/include/__format/formatter_integral.h, third_party/libc++/src/include/__format/formatter_output.h, third_party/libc++/src/include/__format/indic_conjunct_break_table.h, third_party/libc++/src/include/__format/parser_std_format_spec.h, third_party/libc++/src/include/__format/parser_std_format_spec_data.h, third_party/libc++/src/include/__format/unicode.h, third_party/libc++/src/include/__format/width_estimation_table.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::charconv::{ToCharsIntegral, chars_format, chars_format_, to_chars_with_base};
use crate::lib::compare::strong_ordering;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, to_address};
use crate::lib::string::{add_str_string, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::__libcpp_unreachable;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::format::__create_format_arg;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::algorithm::transform;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::bit::countl_one;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::format::{
    HandleReplacementFieldClosure, SubstituteArgIdClosure, __basic_format_arg_value, __copy_first,
    __create_format_arg_string_view, __fill, __fill_code_point, __format_char_i128, __format_char_i32,
    __format_char_u128, __format_char_u32, __format_floating_point_f32, __format_floating_point_f64,
    __format_floating_point_rtf80, __format_integer_i128, __format_integer_i32, __format_integer_with_negative_u128,
    __format_integer_with_negative_u32, __formatter_char, __formatter_floating_point, __formatter_integer,
    __insert_sign, __insert_sign_wrap_iter, __is_continuation, __output_buffer, __parsed_specifications,
    __to_buffer_f32, __to_buffer_f64, __to_buffer_rtf80, __to_buffer_with_fmt_and_precision_f32,
    __to_buffer_with_fmt_and_precision_f64, __to_buffer_with_fmt_and_precision_rtf80, __to_buffer_with_fmt_f32,
    __to_buffer_with_fmt_f64, __to_buffer_with_fmt_rtf80, __write_transformed, __write_using_decimal_separators,
    basic_format_arg, basic_format_arg_handle, basic_format_args, format_context, vformat,
};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::locale_dir::use_facet;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::find_ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::charconv::__hex_to_upper;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{
    PushBack, back_insert_iterator, begin_const, end_const, eq_reverse_iterator, reverse_iterator, sub_wrap_iter,
    sub_wrap_iter_ptr_ptr,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::locale_dir::{locale, numpunct};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{CallWithAlt, CallWithArgsAndArgs};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::monostate;

/// A helper to limit the total size of code units written.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __max_output_size {
    pub __max_size: usize,
    /// The code units that would have been written if there was no limit.
    /// format_to_n returns this value.
    pub __code_units_written: usize,
}

impl __max_output_size {
    /// This function adjusts the size of a (bulk) write operations. It ensures the
    /// number of code units written by a __output_buffer never exceeds
    /// __max_size_ code units.
    #[inline]
    pub unsafe fn __write_request(this: *mut Self, __code_units: usize) -> usize {
        let result: usize = if (*this).__code_units_written < (*this).__max_size {
            __code_units.min((*this).__max_size.wrapping_sub((*this).__code_units_written))
        } else {
            0
        };
        (*this).__code_units_written = (*this).__code_units_written.wrapping_add(__code_units);
        result
    }
}

#[cfg(feature = "tests")]
rt::forward!(__output_buffer as PushBack<i8, 0>: push_back(this: *mut Self, __c: i8) = Self::push_back);

pub type __property = u8;
pub mod __property_ {
    /// Values generated from the data files.
    pub const __CR: u8 = 0;
    pub const CONTROL: u8 = 1;
    pub const EXTEND: u8 = 2;
    pub const EXTENDED_PICTOGRAPHIC: u8 = 3;
    pub const __L: u8 = 4;
    pub const __LF: u8 = 5;
    pub const __LV: u8 = 6;
    pub const __LVT: u8 = 7;
    pub const PREPEND: u8 = 8;
    pub const REGIONAL_INDICATOR: u8 = 9;
    pub const SPACING_MARK: u8 = 10;
    pub const __T: u8 = 11;
    pub const __V: u8 = 12;
    pub const __ZWJ: u8 = 13;
    // The properies below aren't stored in the "database".

    /// Text position properties.
    pub const SOT: u8 = 14;
    pub const EOT: u8 = 15;
    /// The code unit has none of above properties.
    pub const NONE: u8 = 16;
}

/// The entries of the extended grapheme cluster bondary property table.
///
/// The data is generated from
/// - https://www.unicode.org/Public/UCD/latest/ucd/auxiliary/GraphemeBreakProperty.txt
/// - https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-data.txt
///
/// The data has 3 values
/// - bits [0, 3] The property. One of the values generated from the datafiles
///   of \ref __property
/// - bits [4, 10] The size of the range.
/// - bits [11, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
///
/// The 7 bits for the size allow a maximum range of 128 elements. Some ranges
/// in the Unicode tables are larger. They are stored in multiple consecutive
/// ranges in the data table. An alternative would be to store the sizes in a
/// separate 16-bit value. The original MSVC STL code had such an approach, but
/// this approach uses less space for the data and is about 4% faster in the
/// following benchmark.
/// libcxx/benchmarks/std_format_spec_string_unicode.bench.cpp
/// clang-format off
pub static ENTRIES: rt::Const<[u32; 1501]> = rt::Const::new([
    145, 20485, 22545, 26624, 28945, 260609, 346115, 354305, 356355, 1574642, 2365538, 2919106, 3012610, 3016722,
    3022866, 3028994, 3145816, 3178658, 3203073, 3299650, 3375106, 3584098, 3598344, 3602514, 3618834, 3625010,
    3700744, 3704834, 3768738, 4010146, 4151426, 4188162, 4239410, 4249730, 4270114, 4278338, 4376610, 4489240,
    4503682, 4608370, 4657160, 4659698, 4724746, 4837378, 4839434, 4841474, 4845610, 4851826, 4868154, 4876290,
    4878362, 4884578, 4919314, 4982786, 4984858, 5103618, 5107714, 5109786, 5113906, 5126170, 5134362, 5138434,
    5158914, 5181458, 5238786, 5244946, 5249034, 5365762, 5369898, 5376018, 5388306, 5396514, 5408770, 5472274,
    5482498, 5507090, 5511178, 5627906, 5632042, 5638210, 5650450, 5654538, 5658650, 5662722, 5705746, 5754962,
    5769218, 5771290, 5890050, 5894162, 5898250, 5900338, 5912602, 5920794, 5924866, 5941282, 5967890, 6033410,
    6156290, 6158346, 6160386, 6162458, 6172714, 6180906, 6187010, 6207490, 6291458, 6293546, 6299650, 6414338,
    6418466, 6424634, 6434850, 6443058, 6465554, 6492178, 6555650, 6557722, 6676482, 6680586, 6682642, 6686730,
    6688770, 6690842, 6696994, 6705202, 6727698, 6754322, 6789130, 6815762, 6819866, 6936594, 6942722, 6944794,
    6948914, 6959146, 6967338, 6973442, 6975496, 6993922, 7016466, 7079938, 7082010, 7229442, 7239682, 7241754,
    7245858, 7254018, 7258218, 7272450, 7311386, 7440386, 7444490, 7446626, 7485554, 7702530, 7706634, 7708802,
    7749730, 7913490, 7972866, 7976962, 7981058, 7991322, 8095954, 8124426, 8126530, 8138770, 8153250, 8178226,
    8269826, 8480818, 8488970, 8491090, 8505362, 8509466, 8513554, 8564762, 8568850, 8581154, 8620082, 8654850,
    8658954, 8661010, 8677378, 8710146, 8914420, 9110652, 9258363, 10151970, 12095538, 12161058, 12226578, 12292114,
    12427282, 12431370, 12433506, 12447866, 12464130, 12466202, 12470434, 12511234, 12605474, 12611585, 12613634,
    12855314, 12929026, 13172770, 13178938, 13187090, 13191210, 13205530, 13209602, 13211738, 13223970, 13678610,
    13682714, 13686786, 13805578, 13807618, 13809674, 13811810, 13828098, 13832194, 13838450, 13854810, 13867154,
    13891586, 13992418, 14155826, 14163978, 14262418, 14282810, 14290978, 14375042, 14417938, 14422026, 14485514,
    14487602, 14495770, 14499922, 14626818, 14628874, 14630930, 14635050, 14641154, 14643210, 14645314, 14753914,
    14770290, 14786586, 14790674, 15106082, 15114434, 15140874, 15143010, 15165442, 15179778, 15185930, 15187986,
    15598578, 16799745, 16801794, 16803853, 16805905, 16859233, 16900099, 16926723, 16974065, 17203714, 17371139,
    17418243, 17604691, 17647635, 18403347, 18432003, 18628611, 18774019, 18827427, 18858019, 19271683, 19746835,
    19771395, 19791875, 19912755, 19923027, 19937459, 19965715, 20219731, 20463779, 20488195, 20492291, 20506627,
    20514819, 20529155, 20551699, 20586499, 20592643, 20602883, 20606979, 20617251, 20625411, 20650051, 20752419,
    20776963, 20807683, 20838403, 21602323, 22554659, 22599699, 22708227, 22718467, 23558178, 23853058, 24052210,
    25251922, 25264131, 25290755, 25479186, 26523651, 26527747, 87259186, 87269522, 87355410, 87523346, 88084482,
    88092674, 88102914, 88152090, 88156178, 88160266, 88170498, 88342554, 88449274, 88481810, 88539410, 88602626,
    88682610, 88750242, 88772618, 88774658, 88801732, 88866850, 88872970, 88971266, 88973338, 88977458, 88985626,
    88989714, 88993818, 88997890, 89073666, 89213010, 89225242, 89229330, 89233434, 89237522, 89266178, 89284610,
    89286666, 89382914, 89489410, 89493538, 89503762, 89518098, 89524226, 89610250, 89612306, 89616410, 89630730,
    89632770, 90118170, 90122242, 90124314, 90128386, 90130458, 90136586, 90138626, 90177542, 90180007, 90234886,
    90237351, 90292230, 90294695, 90349574, 90352039, 90406918, 90409383, 90464262, 90466727, 90521606, 90524071,
    90578950, 90581415, 90636294, 90638759, 90693638, 90696103, 90750982, 90753447, 90808326, 90810791, 90865670,
    90868135, 90923014, 90925479, 90980358, 90982823, 91037702, 91040167, 91095046, 91097511, 91152390, 91154855,
    91209734, 91212199, 91267078, 91269543, 91324422, 91326887, 91381766, 91384231, 91439110, 91441575, 91496454,
    91498919, 91553798, 91556263, 91611142, 91613607, 91668486, 91670951, 91725830, 91728295, 91783174, 91785639,
    91840518, 91842983, 91897862, 91900327, 91955206, 91957671, 92012550, 92015015, 92069894, 92072359, 92127238,
    92129703, 92184582, 92187047, 92241926, 92244391, 92299270, 92301735, 92356614, 92359079, 92413958, 92416423,
    92471302, 92473767, 92528646, 92531111, 92585990, 92588455, 92643334, 92645799, 92700678, 92703143, 92758022,
    92760487, 92815366, 92817831, 92872710, 92875175, 92930054, 92932519, 92987398, 92989863, 93044742, 93047207,
    93102086, 93104551, 93159430, 93161895, 93216774, 93219239, 93274118, 93276583, 93331462, 93333927, 93388806,
    93391271, 93446150, 93448615, 93503494, 93505959, 93560838, 93563303, 93618182, 93620647, 93675526, 93677991,
    93732870, 93735335, 93790214, 93792679, 93847558, 93850023, 93904902, 93907367, 93962246, 93964711, 94019590,
    94022055, 94076934, 94079399, 94134278, 94136743, 94191622, 94194087, 94248966, 94251431, 94306310, 94308775,
    94363654, 94366119, 94420998, 94423463, 94478342, 94480807, 94535686, 94538151, 94593030, 94595495, 94650374,
    94652839, 94707718, 94710183, 94765062, 94767527, 94822406, 94824871, 94879750, 94882215, 94937094, 94939559,
    94994438, 94996903, 95051782, 95054247, 95109126, 95111591, 95166470, 95168935, 95223814, 95226279, 95281158,
    95283623, 95338502, 95340967, 95395846, 95398311, 95453190, 95455655, 95510534, 95512999, 95567878, 95570343,
    95625222, 95627687, 95682566, 95685031, 95739910, 95742375, 95797254, 95799719, 95854598, 95857063, 95911942,
    95914407, 95969286, 95971751, 96026630, 96029095, 96083974, 96086439, 96141318, 96143783, 96198662, 96201127,
    96256006, 96258471, 96313350, 96315815, 96370694, 96373159, 96428038, 96430503, 96485382, 96487847, 96542726,
    96545191, 96600070, 96602535, 96657414, 96659879, 96714758, 96717223, 96772102, 96774567, 96829446, 96831911,
    96886790, 96889255, 96944134, 96946599, 97001478, 97003943, 97058822, 97061287, 97116166, 97118631, 97173510,
    97175975, 97230854, 97233319, 97288198, 97290663, 97345542, 97348007, 97402886, 97405351, 97460230, 97462695,
    97517574, 97520039, 97574918, 97577383, 97632262, 97634727, 97689606, 97692071, 97746950, 97749415, 97804294,
    97806759, 97861638, 97864103, 97918982, 97921447, 97976326, 97978791, 98033670, 98036135, 98091014, 98093479,
    98148358, 98150823, 98205702, 98208167, 98263046, 98265511, 98320390, 98322855, 98377734, 98380199, 98435078,
    98437543, 98492422, 98494887, 98549766, 98552231, 98607110, 98609575, 98664454, 98666919, 98721798, 98724263,
    98779142, 98781607, 98836486, 98838951, 98893830, 98896295, 98951174, 98953639, 99008518, 99010983, 99065862,
    99068327, 99123206, 99125671, 99180550, 99183015, 99237894, 99240359, 99295238, 99297703, 99352582, 99355047,
    99409926, 99412391, 99467270, 99469735, 99524614, 99527079, 99581958, 99584423, 99639302, 99641767, 99696646,
    99699111, 99753990, 99756455, 99811334, 99813799, 99868678, 99871143, 99926022, 99928487, 99983366, 99985831,
    100040710, 100043175, 100098054, 100100519, 100155398, 100157863, 100212742, 100215207, 100270086, 100272551,
    100327430, 100329895, 100384774, 100387239, 100442118, 100444583, 100499462, 100501927, 100556806, 100559271,
    100614150, 100616615, 100671494, 100673959, 100728838, 100731303, 100786182, 100788647, 100843526, 100845991,
    100900870, 100903335, 100958214, 100960679, 101015558, 101018023, 101072902, 101075367, 101130246, 101132711,
    101187590, 101190055, 101244934, 101247399, 101302278, 101304743, 101359622, 101362087, 101416966, 101419431,
    101474310, 101476775, 101531654, 101534119, 101588998, 101591463, 101646342, 101648807, 101703686, 101706151,
    101761030, 101763495, 101818374, 101820839, 101875718, 101878183, 101933062, 101935527, 101990406, 101992871,
    102047750, 102050215, 102105094, 102107559, 102162438, 102164903, 102219782, 102222247, 102277126, 102279591,
    102334470, 102336935, 102391814, 102394279, 102449158, 102451623, 102506502, 102508967, 102563846, 102566311,
    102621190, 102623655, 102678534, 102680999, 102735878, 102738343, 102793222, 102795687, 102850566, 102853031,
    102907910, 102910375, 102965254, 102967719, 103022598, 103025063, 103079942, 103082407, 103137286, 103139751,
    103194630, 103197095, 103251974, 103254439, 103309318, 103311783, 103366662, 103369127, 103424006, 103426471,
    103481350, 103483815, 103538694, 103541159, 103596038, 103598503, 103653382, 103655847, 103710726, 103713191,
    103768070, 103770535, 103825414, 103827879, 103882758, 103885223, 103940102, 103942567, 103997446, 103999911,
    104054790, 104057255, 104112134, 104114599, 104169478, 104171943, 104226822, 104229287, 104284166, 104286631,
    104341510, 104343975, 104398854, 104401319, 104456198, 104458663, 104513542, 104516007, 104570886, 104573351,
    104628230, 104630695, 104685574, 104688039, 104742918, 104745383, 104800262, 104802727, 104857606, 104860071,
    104914950, 104917415, 104972294, 104974759, 105029638, 105032103, 105086982, 105089447, 105144326, 105146791,
    105201670, 105204135, 105259014, 105261479, 105316358, 105318823, 105373702, 105376167, 105431046, 105433511,
    105488390, 105490855, 105545734, 105548199, 105603078, 105605543, 105660422, 105662887, 105717766, 105720231,
    105775110, 105777575, 105832454, 105834919, 105889798, 105892263, 105947142, 105949607, 106004486, 106006951,
    106061830, 106064295, 106119174, 106121639, 106176518, 106178983, 106233862, 106236327, 106291206, 106293671,
    106348550, 106351015, 106405894, 106408359, 106463238, 106465703, 106520582, 106523047, 106577926, 106580391,
    106635270, 106637735, 106692614, 106695079, 106749958, 106752423, 106807302, 106809767, 106864646, 106867111,
    106921990, 106924455, 106979334, 106981799, 107036678, 107039143, 107094022, 107096487, 107151366, 107153831,
    107208710, 107211175, 107266054, 107268519, 107323398, 107325863, 107380742, 107383207, 107438086, 107440551,
    107495430, 107497895, 107552774, 107555239, 107610118, 107612583, 107667462, 107669927, 107724806, 107727271,
    107782150, 107784615, 107839494, 107841959, 107896838, 107899303, 107954182, 107956647, 108011526, 108013991,
    108068870, 108071335, 108126214, 108128679, 108183558, 108186023, 108240902, 108243367, 108298246, 108300711,
    108355590, 108358055, 108412934, 108415399, 108470278, 108472743, 108527622, 108530087, 108584966, 108587431,
    108642310, 108644775, 108699654, 108702119, 108756998, 108759463, 108814342, 108816807, 108871686, 108874151,
    108929030, 108931495, 108986374, 108988839, 109043718, 109046183, 109101062, 109103527, 109158406, 109160871,
    109215750, 109218215, 109273094, 109275559, 109330438, 109332903, 109387782, 109390247, 109445126, 109447591,
    109502470, 109504935, 109559814, 109562279, 109617158, 109619623, 109674502, 109676967, 109731846, 109734311,
    109789190, 109791655, 109846534, 109848999, 109903878, 109906343, 109961222, 109963687, 110018566, 110021031,
    110075910, 110078375, 110133254, 110135719, 110190598, 110193063, 110247942, 110250407, 110305286, 110307751,
    110362630, 110365095, 110419974, 110422439, 110477318, 110479783, 110534662, 110537127, 110592006, 110594471,
    110649350, 110651815, 110706694, 110709159, 110764038, 110766503, 110821382, 110823847, 110878726, 110881191,
    110936070, 110938535, 110993414, 110995879, 111050758, 111053223, 111108102, 111110567, 111165446, 111167911,
    111222790, 111225255, 111280134, 111282599, 111337478, 111339943, 111394822, 111397287, 111452166, 111454631,
    111509510, 111511975, 111566854, 111569319, 111624198, 111626663, 111681542, 111684007, 111738886, 111741351,
    111796230, 111798695, 111853574, 111856039, 111910918, 111913383, 111968262, 111970727, 112025606, 112028071,
    112082950, 112085415, 112140294, 112142759, 112197638, 112200103, 112254982, 112257447, 112312326, 112314791,
    112369670, 112372135, 112427014, 112429479, 112484358, 112486823, 112541702, 112544167, 112599046, 112601511,
    112656390, 112658855, 112713734, 112716199, 112771078, 112773543, 112828422, 112830887, 112885766, 112888231,
    112943110, 112945575, 113000454, 113002919, 113082732, 113138443, 131657730, 133169394, 133234930, 133691393,
    134017042, 134185137, 135260162, 135725058, 136032322, 139462690, 139470866, 139485234, 139575330, 139589634,
    139929618, 141107250, 141248578, 141907986, 142073906, 142225570, 142348338, 142606346, 142608386, 142610442,
    142721250, 142835714, 142841874, 142866466, 142872586, 142966826, 142972978, 142981146, 142985234, 142993416,
    143003650, 143026184, 143130658, 143210562, 143220746, 143222898, 143271962, 143366146, 143392786, 143396874,
    143497258, 143503490, 143521802, 143523842, 143527960, 143542322, 143552522, 143554562, 143745066, 143751202,
    143757338, 143761458, 143781890, 143788034, 144111618, 144113706, 144119922, 144179218, 144183322, 144300050,
    144306178, 144308234, 144310274, 144312378, 144324634, 144332826, 144336898, 144357378, 144379930, 144388194,
    144408642, 144556034, 144558106, 144562258, 144576514, 144582658, 144586786, 144592906, 144597018, 144601122,
    144607240, 144609282, 144640018, 144812074, 144818290, 144834586, 144838690, 144844810, 144846850, 144896002,
    145063938, 145066010, 145070162, 145082378, 145084418, 145086490, 145090562, 145092618, 145094674, 145098762,
    145100818, 145586178, 145588250, 145592370, 145604666, 145612818, 145616906, 145618962, 145678354, 145850410,
    145856626, 145872922, 145876994, 145879050, 145881106, 146102274, 146104330, 146106370, 146108442, 146112626,
    146335746, 146337802, 146339842, 146346034, 146354186, 146356290, 146890794, 146897026, 146915338, 146917394,
    147423234, 147425354, 147437594, 147445810, 147453960, 147456010, 147458056, 147460106, 147462146, 147753002,
    147759154, 147771410, 147775546, 147783682, 147791882, 147851410, 147953746, 147965962, 147968008, 147970098,
    147994626, 148015186, 148027418, 148031522, 148119640, 148132034, 148158474, 148160530, 148994058, 148996194,
    149012562, 149024778, 149026818, 149197138, 149243914, 149246050, 149260298, 149262354, 149266442, 149268498,
    149522514, 149540866, 149544978, 149551202, 149565448, 149567490, 149704778, 149717010, 149723162, 149727234,
    149729290, 149731330, 150444050, 150448154, 150470674, 150474760, 150476810, 150577178, 150581314, 150597658,
    150601762, 150654978, 161579249, 161611778, 161626338, 185135282, 185159722, 185165858, 190283842, 190414946,
    191567884, 191576124, 192575490, 192580458, 192706610, 192880642, 192905234, 233105426, 233111601, 242746066,
    242844002, 244000834, 244017234, 244029553, 244045938, 244066402, 244142130, 244453410, 248513378, 248634130,
    248752130, 248782850, 248830018, 248842466, 251658338, 251674882, 251713634, 251729938, 251736130, 251951106,
    252280930, 253063170, 253190194, 254238770, 254767122, 256278626, 256516194, 260048883, 260311027, 260597795,
    260667395, 260792403, 260829203, 260861955, 260868243, 260926339, 261042585, 261097699, 261148675, 261191683,
    261197955, 261218355, 261246963, 261509107, 261771251, 262032147, 262133826, 262146035, 262408179, 262669267,
    262813683, 263075827, 263336083, 263456755, 263954611, 264153763, 264265779, 264388723, 264425555, 264519795,
    264598803, 264790755, 264888467, 264912883, 265175027, 265437171, 265698179, 266340339, 266602483, 266864627,
    267126771, 267388915, 267651059, 267913203, 268175315, 1879048689, 1879115250, 1879312369, 1879574514, 1879836402,
    1880066033, 1880328177, 1880590321, 1880852465, 1881114609, 1881376753, 1881638897, 1881901041, 1882163185,
    1882425329, 1882687473, 1882949617, 1883211761, 1883473905, 1883736049, 1883998193, 1884260337, 1884522481,
    1884784625, 1885046769, 1885308913, 1885571057, 1885833201, 1886095345, 1886357489, 1886619633, 1886881777,
    1887143921, 1887404273,
]);

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __get_property(__code_point: u32) -> __property {
    // The algorithm searches for the upper bound of the range and, when found,
    // steps back one entry. This algorithm is used since the code point can be
    // anywhere in the range. After a lower bound is found the next step is to
    // compare whether the code unit is indeed in the range.
    //
    // Since the entry contains a code unit, size, and property the code point
    // being sought needs to be adjusted. Just shifting the code point to the
    // proper position doesn't work; suppose an entry has property 0, size 1,
    // and lower bound 3. This results in the entry 0x1810.
    // When searching for code point 3 it will search for 0x1800, find 0x1810
    // and moves to the previous entry. Thus the lower bound value will never
    // be found.
    // The simple solution is to set the bits belonging to the property and
    // size. Then the upper bound for code point 3 will return the entry after
    // 0x1810. After moving to the previous entry the algorithm arrives at the
    // correct entry.
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 1501>(ENTRIES.p()),
            end_const::<u32, 1501>(ENTRIES.p()),
            &((__code_point << 11) | 0x7ff),
        ),
        ENTRIES.p() as *const u32,
    );
    if i == 0 {
        return __property_::NONE;
    }
    i = i.wrapping_sub(1);
    let upper_bound =
        (*(ENTRIES.p() as *const u32).offset(i) >> 11) + ((*(ENTRIES.p() as *const u32).offset(i) >> 4) & 0x7f);
    if __code_point <= upper_bound {
        return (*(ENTRIES.p() as *const u32).offset(i) & 0xf) as __property;
    }
    __property_::NONE
}

/// The type stored in @ref basic_format_arg.
///
/// @note The 128-bit types are unconditionally in the list to avoid the values
/// of the enums to depend on the availability of 128-bit integers.
///
/// @note The value is stored as a 5-bit value in the __packed_arg_t_bits. This
/// limits the maximum number of elements to 32.
/// When modifying update the test
/// test/libcxx/utilities/format/format.arguments/format.arg/arg_t.compile.pass.cpp
/// It could be packed in 4-bits but that means a new type directly becomes an
/// ABI break. The packed type is 64-bit so this reduces the maximum number of
/// packed elements from 16 to 12.
///
/// @note Some members of this enum are an extension. These extensions need
/// special behaviour in visit_format_arg. There they need to be wrapped in a
/// handle to satisfy the user observable behaviour. The internal function
/// __visit_format_arg doesn't do this wrapping. So in the format functions
/// this function is used to avoid unneeded overhead.
pub type __arg_t = u8;
pub mod __arg_t_ {
    pub const NONE: u8 = 0;
    pub const BOOLEAN: u8 = 1;
    pub const CHAR_TYPE: u8 = 2;
    pub const INT: u8 = 3;
    pub const LONG_LONG: u8 = 4;
    /// extension
    pub const I128: u8 = 5;
    pub const UNSIGNED: u8 = 6;
    pub const UNSIGNED_LONG_LONG: u8 = 7;
    /// extension
    pub const U128: u8 = 8;
    pub const FLOAT: u8 = 9;
    pub const DOUBLE: u8 = 10;
    pub const LONG_DOUBLE: u8 = 11;
    pub const CONST_CHAR_TYPE_PTR: u8 = 12;
    pub const STRING_VIEW: u8 = 13;
    pub const PTR: u8 = 14;
    pub const HANDLE: u8 = 15;
}

pub const PACKED_ARG_T_BITS: u32 = 5;

pub const PACKED_ARG_T_MASK: u8 = 0x1f;

pub const PACKED_TYPES_STORAGE_BITS: u32 = 64;

pub const PACKED_TYPES_MAX: u32 = PACKED_TYPES_STORAGE_BITS / PACKED_ARG_T_BITS;

#[inline]
pub unsafe fn __use_packed_format_arg_store(__size: usize) -> bool { __size <= PACKED_TYPES_MAX as usize }

#[inline]
pub unsafe fn __get_packed_type(mut __types: usize, __id: usize) -> __arg_t {
    if __id > 0 {
        __types = __types.wrapping_shr(__id.wrapping_mul(PACKED_ARG_T_BITS as usize) as u32);
    }
    __types as __arg_t & PACKED_ARG_T_MASK
}

#[cfg(feature = "cctest")]
rt::forward!(*const i8 as CreateFormatArg: __create_format_arg(__value: Self) -> basic_format_arg = __create_format_arg);
#[cfg(feature = "tests")]
rt::forward!(string_view as CreateFormatArg: __create_format_arg(__value: Self) -> basic_format_arg = __create_format_arg_string_view);

#[cfg(feature = "tests")]
pub trait CreateFormatArg: Sized {
    unsafe fn __create_format_arg(__value: Self) -> basic_format_arg;
}

#[cfg(feature = "cctest")]
pub unsafe fn __create_packed_storage<_Args0: Copy>(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value,
    __args: *mut _Args0,
    __args_2: *mut _Args0,
) where
    _Args0: CreateFormatArg,
{
    let mut shift: i32 = 0;
    let arg = <_Args0 as CreateFormatArg>::__create_format_arg(*__args);
    if shift != 0 {
        *__types |= (arg.__type as usize).wrapping_shl(shift as u32);
    } else {
        // Assigns the initial value.
        *__types = arg.__type as usize;
    }
    shift = shift.wrapping_add(PACKED_ARG_T_BITS as i32);
    *__values = arg.__value;
    __values = __values.add(1);
    let arg_2 = <_Args0 as CreateFormatArg>::__create_format_arg(*__args_2);
    if shift != 0 {
        *__types |= (arg_2.__type as usize).wrapping_shl(shift as u32);
    } else {
        *__types = arg_2.__type as usize;
    }
    shift = shift.wrapping_add(PACKED_ARG_T_BITS as i32);
    *__values = arg_2.__value;
    __values = __values.add(1);
}

#[cfg(feature = "cctest")]
rt::forward!(*mut usize as CreatePackedStorage<*const i8, *const i8>: __create_packed_storage(__types: Self, __values: *mut __basic_format_arg_value, __args: *mut *const i8, __args_2: *mut *const i8) = __create_packed_storage::<*const i8>);
#[cfg(feature = "cctest")]
rt::forward!(*mut usize as CreatePackedStorage<string_view, string_view>: __create_packed_storage(__types: Self, __values: *mut __basic_format_arg_value, __args: *mut string_view, __args_2: *mut string_view) = __create_packed_storage::<string_view>);
#[cfg(feature = "cctest")]
rt::forward!(*mut usize as CreatePackedStorage<string, string>: __create_packed_storage(__types: Self, __values: *mut __basic_format_arg_value, __args: *mut string, __args_2: *mut string) = crate::test_::cctest::copies::lib::format::__create_packed_storage);
#[cfg(feature = "unittests")]
rt::forward!(*mut usize as CreatePackedStorage<string_view, string>: __create_packed_storage(__types: Self, __values: *mut __basic_format_arg_value, __args: *mut string_view, __args_2: *mut string) = crate::test_::unittests::copies::lib::format::__create_packed_storage);

#[cfg(feature = "tests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __packed_format_arg_store<const NP: usize> {
    pub __values: [__basic_format_arg_value; NP],
    pub __types: usize,
}

#[cfg(feature = "tests")]
impl<const NP: usize> __packed_format_arg_store<NP> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __values: {
                let mut v = rt::room::<[__basic_format_arg_value; NP]>();
                rt::construct_array(&raw mut v as *mut __basic_format_arg_value, rt::len(&raw const v), |e_2| {
                    *e_2 = __basic_format_arg_value::new()
                });
                v
            },
            __types: 0,
        }
    }
}

#[cfg(feature = "tests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store<_Args0, _Args1> {
    pub __storage: __packed_format_arg_store<2>,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

#[cfg(feature = "tests")]
impl<_Args0: Copy, _Args1: Copy> __format_arg_store<_Args0, _Args1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __args: *mut _Args0, __args_2: *mut _Args1)
    where
        *mut usize: CreatePackedStorage<_Args0, _Args1>,
    {
        (*this).__storage = __packed_format_arg_store::<2>::new();
        <*mut usize as CreatePackedStorage<_Args0, _Args1>>::__create_packed_storage(
            &raw mut (*this).__storage.__types,
            &raw mut (*this).__storage.__values as *mut __basic_format_arg_value,
            __args,
            __args_2,
        );
    }
}

#[cfg(feature = "tests")]
pub trait CreatePackedStorage<_Args0, _Args1>: Sized {
    unsafe fn __create_packed_storage(
        __types: *mut usize,
        __values: *mut __basic_format_arg_value,
        __args: *mut _Args0,
        __args_2: *mut _Args1,
    );
}

#[cfg(feature = "tests")]
impl basic_format_args {
    #[inline]
    pub unsafe fn new<_Args0: Copy, _Args1: Copy>(__store: *const __format_arg_store<_Args0, _Args1>) -> Self {
        let mut this = Self { __size: 2, __values: std::ptr::null::<__basic_format_arg_value>(), __types: 0 };
        this.__values = &raw const (*__store).__storage.__values as *const __basic_format_arg_value;
        this.__types = (*__store).__storage.__types;
        this
    }
}

#[inline]
pub unsafe fn __throw_format_error(__s: *const i8) -> ! {
    __libcpp_verbose_abort(c"format_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __s)
}

#[cfg(feature = "tests")]
pub unsafe fn make_format_args<_Args0: Copy, _Args1: Copy>(
    __args: *mut _Args0,
    __args_2: *mut _Args1,
) -> __format_arg_store<_Args0, _Args1>
where
    *mut usize: CreatePackedStorage<_Args0, _Args1>,
{
    rt::local!(v = __format_arg_store::<_Args0, _Args1>::construct(__args, __args_2));
    *v
}

#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<i128, i128, 0, (), 0, 0>: call(this: *const Self, __arg: i128) = Self::call_i128);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<bool, bool, 0, (), 0, 0>: call(this: *const Self, __arg: bool) = Self::call_bool);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<i8, i8, 0, (), 0, 0>: call(this: *const Self, __arg: i8) = Self::call_i8);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<*const i8, *const i8, 0, (), 0, 0>: call(this: *const Self, __arg: *const i8) = Self::call_str);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<*const rt::c_void, *const rt::c_void, 0, (), 0, 0>: call(this: *const Self, __arg: *const rt::c_void) = Self::call_void);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<f64, f64, 0, (), 0, 0>: call(this: *const Self, __arg: f64) = Self::call_f64);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<f32, f32, 0, (), 0, 0>: call(this: *const Self, __arg: f32) = Self::call_f32);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<i32, i32, 0, (), 0, 0>: call(this: *const Self, __arg: i32) = Self::call_i32);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<i64, i64, 0, (), 0, 0>: call(this: *const Self, __arg: i64) = Self::call_i64);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<basic_format_arg_handle, basic_format_arg_handle, 0, (), 0, 0>: call(this: *const Self, __arg: basic_format_arg_handle) = Self::call_basic_format_arg_handle);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<monostate, monostate, 0, (), 0, 0>: call(this: *const Self, __arg: monostate) = Self::call_monostate);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<string_view, string_view, 0, (), 0, 0>: call(this: *const Self, __arg: string_view) = Self::call_string_view);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<u128, u128, 0, (), 0, 0>: call(this: *const Self, __arg: u128) = Self::call_u128);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<u32, u32, 0, (), 0, 0>: call(this: *const Self, __arg: u32) = Self::call_u32);
#[cfg(feature = "tests")]
rt::forward!(HandleReplacementFieldClosure as CallWithAlt<u64, u64, 0, (), 0, 0>: call(this: *const Self, __arg: u64) = Self::call_u64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string<_Args0, _Args1> {
    pub __str: string_view,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

impl<_Args0: Copy, _Args1: Copy> basic_format_string<_Args0, _Args1> {
    #[inline]
    pub unsafe fn get(self) -> string_view { self.__str }
}

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn format<_Args0: Copy, _Args1: Copy, T: Copy, U: Copy>(
    ret: *mut string,
    __fmt: basic_format_string<_Args0, _Args1>,
    __args: *mut T,
    __args_2: *mut U,
) where
    *mut usize: CreatePackedStorage<T, U>,
{
    vformat(ret, __fmt.get(), basic_format_args::new::<T, U>(&make_format_args::<T, U>(__args, __args_2)));
}

/// The maximum value of a numeric argument.
///
/// This is used for:
/// * arg-id
/// * width as value or arg-id.
/// * precision as value or arg-id.
///
/// The value is compatible with the maximum formatting width and precision
/// using the `%*` syntax on a 32-bit system.
pub const NUMBER_MAX: u32 = 2147483647;

#[cfg(feature = "tests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatterI8 {
    pub base: __formatter_char,
}

#[cfg(feature = "tests")]
impl FormatterI8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __formatter_char::new() } }
}

#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBuffer<f64>: __to_buffer(__first: Self, __last: Self, __value: f64) -> Self = __to_buffer_f64);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBuffer<f32>: __to_buffer(__first: Self, __last: Self, __value: f32) -> Self = __to_buffer_f32);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBuffer<rt::f80>: __to_buffer(__first: Self, __last: Self, __value: rt::f80) -> Self = __to_buffer_rtf80);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmt<f64>: __to_buffer(__first: Self, __last: Self, __value: f64, __fmt: chars_format) -> Self = __to_buffer_with_fmt_f64);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmt<f32>: __to_buffer(__first: Self, __last: Self, __value: f32, __fmt: chars_format) -> Self = __to_buffer_with_fmt_f32);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmt<rt::f80>: __to_buffer(__first: Self, __last: Self, __value: rt::f80, __fmt: chars_format) -> Self = __to_buffer_with_fmt_rtf80);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmtAndPrecision<f64>: __to_buffer(__first: Self, __last: Self, __value: f64, __fmt: chars_format, __precision: i32) -> Self = __to_buffer_with_fmt_and_precision_f64);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmtAndPrecision<f32>: __to_buffer(__first: Self, __last: Self, __value: f32, __fmt: chars_format, __precision: i32) -> Self = __to_buffer_with_fmt_and_precision_f32);
#[cfg(feature = "tests")]
rt::forward!(*mut i8 as ToBufferWithFmtAndPrecision<rt::f80>: __to_buffer(__first: Self, __last: Self, __value: rt::f80, __fmt: chars_format, __precision: i32) -> Self = __to_buffer_with_fmt_and_precision_rtf80);

#[inline]
pub unsafe fn __float_buffer_size<const N: i32, const M: i32>(__precision: i32) -> usize {
    (4 + N).wrapping_add(__precision).wrapping_add(M) as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF32 {
    pub _empty: u8,
}

impl TraitsF32 {
    pub const MAX_INTEGRAL: i32 = 38;

    pub const MAX_FRACTIONAL: i32 = 149;

    pub const MAX_FRACTIONAL_VALUE: i32 = 3;

    pub const STACK_BUFFER_SIZE: usize = 256;

    pub const HEX_PRECISION_DIGITS: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraitsF64 {
    pub _empty: u8,
}

impl TraitsF64 {
    pub const MAX_INTEGRAL: i32 = 308;

    pub const MAX_FRACTIONAL: i32 = 1074;

    pub const MAX_FRACTIONAL_VALUE: i32 = 4;

    pub const STACK_BUFFER_SIZE: usize = 1024;

    pub const HEX_PRECISION_DIGITS: i32 = 4;
}

/// Helper class to store the conversion buffer.
///
/// Depending on the maximum size required for a value, the buffer is allocated
/// on the stack or the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_buffer<_Fp, const N: usize> {
    pub __precision: i32,
    pub __num_trailing_zeros: i32,
    pub __size: usize,
    pub __begin: *mut i8,
    pub __buffer: [i8; N],
    pub _of: std::marker::PhantomData<_Fp>,
}

impl<_Fp: Copy, const N: usize> __float_buffer<_Fp, N> {
    /// TODO FMT Improve this constructor to do a better estimate.
    /// When using a scientific formatting with a precision of 6 a stack buffer
    /// will always suffice. At the moment that isn't important since floats and
    /// doubles use a stack buffer, unless the precision used in the format string
    /// is large.
    /// When supporting long doubles the __max_integral part becomes 4932 which
    /// may be too much for some platforms. For these cases a better estimate is
    /// required.
    #[inline]
    pub unsafe fn construct<const M: i32, const K: i32, const L: i32, const N2: usize>(
        this: *mut Self,
        __precision: i32,
    ) {
        (*this).__precision = if __precision != -1 { __precision } else { M };
        (*this).__num_trailing_zeros = 0;
        // When the precision is larger than _Traits::__max_fractional the digits in
        // the range (_Traits::__max_fractional, precision] will contain the value
        // zero. There's no need to request to_chars to write these zeros:
        // - When the value is large a temporary heap buffer needs to be allocated.
        // - When to_chars writes the values they need to be "copied" to the output:
        //   - char: std::fill on the output iterator is faster than std::copy.
        //   - wchar_t: same argument as char, but additional std::copy won't work.
        //     The input is always a char buffer, so every char in the buffer needs
        //     to be converted from a char to a wchar_t.
        if (*this).__precision > M {
            (*this).__num_trailing_zeros = (*this).__precision.wrapping_sub(M);
            (*this).__precision = M;
        }
        (*this).__size = __float_buffer_size::<K, L>((*this).__precision);
        if (*this).__size > N2 {
            // The allocated buffer's contents don't need initialization.
            (*this).__begin = allocator::<i8>::allocate_2(&mut rt::zeroed!(allocator<i8>), (*this).__size);
        } else {
            (*this).__begin = &raw mut (*this).__buffer as *mut i8;
        }
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(this: *mut Self) {
        if (*this).__size > M {
            allocator::<i8>::deallocate(&mut rt::zeroed!(allocator<i8>), (*this).__begin, (*this).__size);
        }
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i8 { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i8 { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn __precision(this: *const Self) -> i32 { (*this).__precision }

    #[inline]
    pub unsafe fn __num_trailing_zeros(this: *const Self) -> i32 { (*this).__num_trailing_zeros }

    #[inline]
    pub unsafe fn __remove_trailing_zeros(this: *mut Self) { (*this).__num_trailing_zeros = 0; }

    #[inline]
    pub unsafe fn __add_trailing_zeros(this: *mut Self, __zeros: i32) {
        (*this).__num_trailing_zeros = (*this).__num_trailing_zeros.wrapping_add(__zeros);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __float_result {
    /// Points at the beginning of the integral part in the buffer.
    ///
    /// When there's no sign character this points at the start of the buffer.
    pub __integral: *mut i8,
    /// Points at the radix point, when not present it's the same as \ref __last.
    pub __radix_point: *mut i8,
    /// Points at the exponent character, when not present it's the same as \ref __last.
    pub __exponent: *mut i8,
    /// Points beyond the last written element in the buffer.
    pub __last: *mut i8,
}

/// Finds the position of the exponent character 'e' at the end of the buffer.
///
/// Assuming there is an exponent the input will terminate with
/// eSdd and eSdddd (S = sign, d = digit)
///
/// \returns a pointer to the exponent or __last when not found.
#[inline]
pub unsafe fn __find_exponent(mut __first: *mut i8, __last: *mut i8) -> *mut i8 {
    let size: isize = rt::ptr_diff(__last, __first);
    if size >= 4 {
        __first = __last.offset(size.min(6).wrapping_neg());
        while __first != __last.sub(3) {
            if *__first as u8 == b'e' {
                return __first;
            }
            __first = __first.add(1);
        }
    }
    __last
}

pub trait ToBuffer<_Tp>: Sized {
    unsafe fn __to_buffer(__first: *mut i8, __last: *mut i8, __value: _Tp) -> *mut i8;
}

#[cfg(feature = "tests")]
pub unsafe fn __format_buffer_default<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBuffer<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last =
        <*mut i8 as ToBuffer<_Tp>>::__to_buffer(__integral, __float_buffer::<_Fp, N>::end(__buffer), __value);
    result.__exponent = __find_exponent(result.__integral, result.__last);
    // Constrains:
    // - There's at least one decimal digit before the radix point.
    // - The radix point, when present, is placed before the exponent.
    result.__radix_point = find_ptr::<*mut i8, i8, i8>(result.__integral.add(1), result.__exponent, b'.' as i8);
    // When the radix point isn't found its position is the exponent instead of
    // __result.__last.
    if result.__radix_point == result.__exponent {
        result.__radix_point = result.__last;
    }
    // clang-format off
    // clang-format on

    result
}

pub trait ToBufferWithFmt<_Tp>: Sized {
    unsafe fn __to_buffer(__first: *mut i8, __last: *mut i8, __value: _Tp, __fmt: chars_format) -> *mut i8;
}

pub trait ToBufferWithFmtAndPrecision<_Tp>: Sized {
    unsafe fn __to_buffer(
        __first: *mut i8,
        __last: *mut i8,
        __value: _Tp,
        __fmt: chars_format,
        __precision: i32,
    ) -> *mut i8;
}

#[cfg(feature = "tests")]
pub unsafe fn __format_buffer_hexadecimal_lower_case<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmt<_Tp> + ToBufferWithFmtAndPrecision<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    if __precision == -1 {
        result.__last = <*mut i8 as ToBufferWithFmt<_Tp>>::__to_buffer(
            __integral,
            __float_buffer::<_Fp, N>::end(__buffer),
            __value,
            chars_format_::HEX,
        );
    } else {
        result.__last = <*mut i8 as ToBufferWithFmtAndPrecision<_Tp>>::__to_buffer(
            __integral,
            __float_buffer::<_Fp, N>::end(__buffer),
            __value,
            chars_format_::HEX,
            __precision,
        );
    }
    // H = one or more hex-digits
    // S = sign
    // D = one or more decimal-digits
    // When the fractional part is zero and no precision the output is 0p+0
    // else the output is                                              0.HpSD
    // So testing the second position can differentiate between these two cases.
    let mut first = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        // One digit is the minimum
        // 0.hpSd
        //       ^-- last
        //     ^---- integral = end of search
        // ^-------- start of search
        // 0123456
        //
        // Four digits is the maximum
        // 0.hpSdddd
        //          ^-- last
        //        ^---- integral = end of search
        //    ^-------- start of search
        // 0123456789
        let last = result.__last.sub(2);
        first = last.offset((M as isize).wrapping_neg());
        result.__exponent = find_ptr::<*mut i8, i8, i8>(first, last, b'p' as i8);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format off
    // clang-format on

    result
}

#[cfg(feature = "tests")]
pub unsafe fn __format_buffer_hexadecimal_upper_case<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmt<_Tp> + ToBufferWithFmtAndPrecision<_Tp>,
{
    let result = __format_buffer_hexadecimal_lower_case::<_Fp, N, _Tp, M>(__buffer, __value, __precision, __integral);
    transform(result.__integral, result.__exponent, result.__integral, Some(__hex_to_upper));
    *result.__exponent = b'P' as i8;
    result
}

pub unsafe fn __format_buffer_scientific_lower_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBufferWithFmtAndPrecision<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::SCIENTIFIC,
        __precision,
    );
    let first = __integral.add(1);
    if *first as u8 == b'.' {
        result.__radix_point = first;
        result.__exponent = __find_exponent(first.add(1), result.__last);
    } else {
        result.__radix_point = result.__last;
        result.__exponent = first;
    }
    // clang-format off
    // clang-format on
    result
}

pub unsafe fn __format_buffer_scientific_upper_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp>,
{
    let result = __format_buffer_scientific_lower_case::<_Fp, N, _Tp>(__buffer, __value, __precision, __integral);
    *result.__exponent = b'E' as i8;
    result
}

pub unsafe fn __format_buffer_fixed<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *const __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp>,
{
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBufferWithFmtAndPrecision<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::FIXED,
        __precision,
    );
    // When there's no precision there's no radix point.
    // Else the radix point is placed at __precision + 1 from the end.
    // By converting __precision to a bool the subtraction can be done
    // unconditionally.
    result.__radix_point =
        result.__last.offset((__precision.wrapping_add((__precision != 0) as i32) as isize).wrapping_neg());
    result.__exponent = result.__last;
    // clang-format off
    // clang-format on
    result
}

#[cfg(feature = "tests")]
pub unsafe fn __format_buffer_general_lower_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp>,
{
    __float_buffer::<_Fp, N>::__remove_trailing_zeros(__buffer);
    let mut result = rt::room!(__float_result);
    result.__integral = __integral;
    result.__last = <*mut i8 as ToBufferWithFmtAndPrecision<_Tp>>::__to_buffer(
        __integral,
        __float_buffer::<_Fp, N>::end(__buffer),
        __value,
        chars_format_::GENERAL,
        __precision,
    );
    let first = __integral.add(1);
    if first == result.__last {
        result.__radix_point = result.__last;
        result.__exponent = result.__last;
    } else {
        result.__exponent = __find_exponent(first, result.__last);
        if result.__exponent != result.__last {
            // In scientific mode if there's a radix point it will always be after
            // the first digit. (This is the position __first points at).
            result.__radix_point = if *first as u8 == b'.' { first } else { result.__last };
        } else {
            // In fixed mode the algorithm truncates trailing spaces and possibly the
            // radix point. There's no good guess for the position of the radix point
            // therefore scan the output after the first digit.
            result.__radix_point = find_ptr::<*mut i8, i8, i8>(first, result.__last, b'.' as i8);
        }
    }
    // clang-format off
    // clang-format on

    result
}

#[cfg(feature = "tests")]
pub unsafe fn __format_buffer_general_upper_case<_Fp: Copy, const N: usize, _Tp: Copy>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __precision: i32,
    __integral: *mut i8,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp>,
{
    let result = __format_buffer_general_lower_case::<_Fp, N, _Tp>(__buffer, __value, __precision, __integral);
    if result.__exponent != result.__last {
        *result.__exponent = b'E' as i8;
    }
    result
}

/// Fills the buffer with the data based on the requested formatting.
///
/// This function, when needed, turns the characters to upper case and
/// determines the "interesting" locations which are returned to the caller.
///
/// This means the caller never has to convert the contents of the buffer to
/// upper case or search for radix points and the location of the exponent.
/// This gives a bit of overhead. The original code didn't do that, but due
/// to the number of possible additional work needed to turn this number to
/// the proper output the code was littered with tests for upper cases and
/// searches for radix points and exponents.
/// - When a precision larger than the type's precision is selected
///   additional zero characters need to be written before the exponent.
/// - alternate form needs to add a radix point when not present.
/// - localization needs to do grouping in the integral part.
#[cfg(feature = "tests")]
pub unsafe fn __format_buffer<_Fp: Copy, const N: usize, _Tp: Copy, const M: i32>(
    __buffer: *mut __float_buffer<_Fp, N>,
    __value: _Tp,
    __negative: bool,
    __has_precision: bool,
    __sign: __sign,
    __type: __type,
) -> __float_result
where
    *mut i8: ToBufferWithFmtAndPrecision<_Tp> + ToBuffer<_Tp> + ToBufferWithFmt<_Tp>,
{
    let first = __insert_sign(__float_buffer::<_Fp, N>::begin(__buffer), __negative, __sign);
    match __type {
        __type_::DEFAULT => {
            if __has_precision {
                __format_buffer_general_lower_case::<_Fp, N, _Tp>(
                    __buffer,
                    __value,
                    __float_buffer::<_Fp, N>::__precision(__buffer),
                    first,
                )
            } else {
                __format_buffer_default::<_Fp, N, _Tp>(__buffer, __value, first)
            }
        }
        __type_::HEXFLOAT_LOWER_CASE => __format_buffer_hexadecimal_lower_case::<_Fp, N, _Tp, M>(
            __buffer,
            __value,
            if __has_precision { __float_buffer::<_Fp, N>::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::HEXFLOAT_UPPER_CASE => __format_buffer_hexadecimal_upper_case::<_Fp, N, _Tp, M>(
            __buffer,
            __value,
            if __has_precision { __float_buffer::<_Fp, N>::__precision(__buffer) } else { -1 },
            first,
        ),
        __type_::SCIENTIFIC_LOWER_CASE => __format_buffer_scientific_lower_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::SCIENTIFIC_UPPER_CASE => __format_buffer_scientific_upper_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::FIXED_LOWER_CASE | __type_::FIXED_UPPER_CASE => __format_buffer_fixed::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::GENERAL_LOWER_CASE => __format_buffer_general_lower_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        __type_::GENERAL_UPPER_CASE => __format_buffer_general_upper_case::<_Fp, N, _Tp>(
            __buffer,
            __value,
            __float_buffer::<_Fp, N>::__precision(__buffer),
            first,
        ),
        _ => __libcpp_unreachable(),
    }
}

#[cfg(feature = "tests")]
pub unsafe fn __format_locale_specific_form<_Fp: Copy, const N: usize>(
    mut __out_it: back_insert_iterator<__output_buffer>,
    __buffer: *const __float_buffer<_Fp, N>,
    __result: *const __float_result,
    __loc: *mut locale,
    mut __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer> {
    let np = use_facet(__loc);
    let mut grouping = rt::room!(string);
    numpunct::grouping(&raw mut grouping, np);
    let _grouping = rt::guard(&raw mut grouping);
    let mut first = (*__result).__integral;
    // When no radix point or exponent are present __last will be __result.__last.
    let last: *mut i8 = rt::min((*__result).__radix_point, (*__result).__exponent);
    let digits: isize = rt::ptr_diff(last, first);
    if !string::empty(&raw const grouping) {
        if digits <= *string::index_mut(&raw mut grouping, 0) as isize {
            string::clear(&raw mut grouping);
        } else {
            {
                rt::temp!(t, string);
                __determine_grouping(t.p(), digits, &raw const grouping);
                string::assign_move(&raw mut grouping, t.live());
            }
        }
    }
    // Formatted string
    // Not yet rendered zeros
    // Grouping contains one
    let size: isize = rt::ptr_diff((*__result).__last, __float_buffer::<_Fp, N>::begin(__buffer))
        .wrapping_add(__float_buffer::<_Fp, N>::__num_trailing_zeros(__buffer) as isize)
        .wrapping_add(string::size(&raw const grouping) as isize)
        .wrapping_sub(!string::empty(&raw const grouping) as isize); // additional character
    let mut padding = __padding_size_result { __before: 0, __after: 0 };
    let zero_padding = __specs.__alignment() == __alignment_::ZERO_PADDING;
    if size < __specs.__width as isize {
        if zero_padding {
            __specs.set___alignment(__alignment_::RIGHT);
            __specs.__fill.__data[0] = b'0' as i8;
        }
        padding = __padding_size(size as usize, __specs.__width as usize, __specs.__alignment());
    }
    // sign and (zero padding or alignment)
    if zero_padding && first != __float_buffer::<_Fp, N>::begin(__buffer) {
        back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            *__float_buffer::<_Fp, N>::begin(__buffer),
        );
    }
    __out_it = __fill_code_point(__out_it, padding.__before, __specs.__fill);
    if !zero_padding && first != __float_buffer::<_Fp, N>::begin(__buffer) {
        back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            *__float_buffer::<_Fp, N>::begin(__buffer),
        );
    }
    // integral part
    if string::empty(&raw const grouping) {
        __out_it = __copy_first(first, digits as usize, __out_it);
    } else {
        let mut r = string::rbegin_mut(&raw mut grouping);
        let e = string::rend(&raw mut grouping).sub(1);
        let sep = numpunct::thousands_sep(np);
        // The output is divided in small groups of numbers to write:
        // - A group before the first separator.
        // - A separator and a group, repeated for the number of separators.
        // - A group after the last separator.
        // This loop achieves that process by testing the termination condition
        // midway in the loop.
        loop {
            __out_it = __copy_first(first, *r.deref() as usize, __out_it);
            first = first.offset(*r.deref() as isize);
            if eq_reverse_iterator::<i8>(r, e) {
                break;
            }
            reverse_iterator::<__wrap_iter<*mut i8>>::inc_2(&raw mut r);
            back_insert_iterator::<__output_buffer>::assign_copy::<i8>(
                back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                    &raw mut __out_it,
                    0,
                )),
                sep,
            );
        }
    }
    // fractional part
    if (*__result).__radix_point != (*__result).__last {
        let a = numpunct::decimal_point(np);
        back_insert_iterator::<__output_buffer>::assign_move::<i8>(
            back_insert_iterator::<__output_buffer>::deref(&mut back_insert_iterator::<__output_buffer>::post_inc(
                &raw mut __out_it,
                0,
            )),
            a,
        );
        __out_it = __copy::<*mut i8>((*__result).__radix_point.add(1), (*__result).__exponent, __out_it);
        __out_it = __fill(__out_it, __float_buffer::<_Fp, N>::__num_trailing_zeros(__buffer) as usize, b'0' as i8);
    }
    // exponent
    if (*__result).__exponent != (*__result).__last {
        __out_it = __copy::<*mut i8>((*__result).__exponent, (*__result).__last, __out_it);
    }
    // alignment
    __fill_code_point(__out_it, padding.__after, __specs.__fill)
}

#[cfg(feature = "tests")]
rt::forward!(f64 as FormatFloatingPoint: __format_floating_point(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_floating_point_f64);
#[cfg(feature = "tests")]
rt::forward!(f32 as FormatFloatingPoint: __format_floating_point(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_floating_point_f32);
#[cfg(feature = "tests")]
rt::forward!(rt::f80 as FormatFloatingPoint: __format_floating_point(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_floating_point_rtf80);

#[cfg(feature = "tests")]
impl __formatter_floating_point {
    #[inline]
    pub unsafe fn format<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatFloatingPoint,
    {
        <_Tp as FormatFloatingPoint>::__format_floating_point(
            __value,
            __ctx,
            self.__parser.__get_parsed_std_specifications(__ctx),
        )
    }
}

#[cfg(feature = "tests")]
pub trait FormatFloatingPoint: Sized {
    unsafe fn __format_floating_point(
        __value: Self,
        __ctx: *mut format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

#[cfg(feature = "tests")]
impl __formatter_integer {
    #[inline]
    pub unsafe fn format<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatChar + FormatInteger,
    {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return <_Tp as FormatChar>::__format_char(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        <_Tp as FormatInteger>::__format_integer(__value, __ctx, specs)
    }

    #[inline]
    pub unsafe fn format_2<_Tp: Copy>(
        self,
        __value: _Tp,
        __ctx: *mut format_context,
    ) -> back_insert_iterator<__output_buffer>
    where
        _Tp: FormatCharU128 + FormatIntegerU128,
    {
        let specs = self.__parser.__get_parsed_std_specifications(__ctx);
        if specs.__std.__type == __type_::CHAR {
            return <_Tp as FormatCharU128>::__format_char(__value, format_context::out(__ctx), specs);
        }
        // Reduce the number of instantiation of the integer formatter
        <_Tp as FormatIntegerU128>::__format_integer(__value, __ctx, specs, false)
    }
}

#[cfg(feature = "tests")]
pub trait FormatChar: Sized {
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

#[cfg(feature = "tests")]
pub trait FormatCharU128: Sized {
    unsafe fn __format_char(
        __value: Self,
        __out_it: back_insert_iterator<__output_buffer>,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

#[cfg(feature = "tests")]
pub trait FormatIntegerU128: Sized {
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut format_context,
        __specs: __parsed_specifications,
        __negative: bool,
    ) -> back_insert_iterator<__output_buffer>;
}

#[cfg(feature = "tests")]
pub trait FormatInteger: Sized {
    unsafe fn __format_integer(
        __value: Self,
        __ctx: *mut format_context,
        __specs: __parsed_specifications,
    ) -> back_insert_iterator<__output_buffer>;
}

/// Determines the required grouping based on the size of the input.
///
/// The grouping's last element will be repeated. For simplicity this repeating
/// is unwrapped based on the length of the input. (When the input is short some
/// groups are not processed.)
///
/// @returns The size of the groups to write. This means the number of
/// separator characters written is size() - 1.
///
/// @note Since zero-sized groups cause issues they are silently ignored.
///
/// @note The grouping field of the locale is always a @c std::string,
/// regardless whether the @c std::numpunct's type is @c char or @c wchar_t.
#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __determine_grouping(ret: *mut string, mut __size: isize, __grouping: *const string) {
    *ret = string::new();
    let _r = rt::guard(ret);
    let end = string::end(__grouping).sub(1);
    let mut ptr = string::begin(__grouping);
    loop {
        __size = __size.wrapping_sub(*ptr.deref() as isize);
        if __size > 0 {
            string::push_back(ret, *ptr.deref());
        } else {
            // __size <= 0 so the value pushed will be <= *__ptr.
            string::push_back(ret, (*ptr.deref()).wrapping_add(__size as i8));
            core::mem::forget(_r);
            return;
        }
        // Proceed to the next group.
        if !eq_wrap_iter_wrap_iter::<i8>(ptr, end) {
            loop {
                __wrap_iter::<*const i8>::inc(&raw mut ptr);
                // Skip grouping with a width of 0.
                if !(*ptr.deref() == 0 && !eq_wrap_iter_wrap_iter::<i8>(ptr, end)) {
                    break;
                }
            }
        }
    }
}

#[cfg(feature = "tests")]
rt::forward!(i128 as FormatChar: __format_char(__value: Self, __out_it: back_insert_iterator<__output_buffer>, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_char_i128);
#[cfg(feature = "tests")]
rt::forward!(i32 as FormatChar: __format_char(__value: Self, __out_it: back_insert_iterator<__output_buffer>, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_char_i32);
#[cfg(feature = "tests")]
rt::forward!(u128 as FormatCharU128: __format_char(__value: Self, __out_it: back_insert_iterator<__output_buffer>, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_char_u128);
#[cfg(feature = "tests")]
rt::forward!(u32 as FormatCharU128: __format_char(__value: Self, __out_it: back_insert_iterator<__output_buffer>, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_char_u32);

//
// Integer

/// Wrapper around @ref to_chars, returning the output iterator.
pub unsafe fn __to_buffer<_Tp: Copy>(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: _Tp,
    __base: i32,
) -> __wrap_iter<*mut i8>
where
    *mut i8: ToCharsIntegral<_Tp>,
{
    // TODO FMT Evaluate code overhead due to not calling the internal function
    // directly. (Should be zero overhead.)
    let r = to_chars_with_base::<_Tp>(to_address::<*mut i8>(__first), to_address::<*mut i8>(__last), __value, __base);
    let diff: isize = rt::ptr_diff(r.ptr, to_address::<*mut i8>(__first));
    __first.add(diff)
}

#[cfg(feature = "tests")]
pub unsafe fn __format_integer<_Tp: Copy>(
    __value: _Tp,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications,
    __negative: bool,
    __begin: __wrap_iter<*mut i8>,
    __end: __wrap_iter<*mut i8>,
    mut __prefix: *const i8,
    __base: i32,
) -> back_insert_iterator<__output_buffer>
where
    *mut i8: ToCharsIntegral<_Tp>,
{
    let mut first = __insert_sign_wrap_iter(__begin, __negative, __specs.__std.__sign());
    if __specs.__std.__alternate_form() && !__prefix.is_null() {
        while *__prefix != 0 {
            *__wrap_iter::<*mut i8>::post_inc(&raw mut first, 0).deref() = *__prefix;
            __prefix = __prefix.add(1);
        }
    }
    let last = __to_buffer::<_Tp>(first, __end, __value, __base);
    if __specs.__std.__locale_specific_form() {
        let np: *const numpunct = {
            rt::temp!(t, locale);
            format_context::locale(t.p(), __ctx);
            use_facet(t.live())
        };
        let mut grouping = rt::room!(string);
        numpunct::grouping(&raw mut grouping, np);
        let _grouping = rt::guard(&raw mut grouping);
        let size = sub_wrap_iter_ptr_ptr::<i8>(last, first);
        // Writing the grouped form has more overhead than the normal output
        // routines. If there will be no separators written the locale-specific
        // form is identical to the normal routine. Test whether to grouped form
        // is required.
        if !string::empty(&raw const grouping) && size > *string::index_mut(&raw mut grouping, 0) as isize {
            return {
                rt::temp!(t, string);
                __write_using_decimal_separators(
                    format_context::out(__ctx),
                    __begin,
                    first,
                    last,
                    {
                        __determine_grouping(t.p(), size, &raw const grouping);
                        t.live()
                    },
                    numpunct::thousands_sep(np),
                    __specs,
                )
            };
        }
    }
    let mut out_it = format_context::out(__ctx);
    if __specs.__alignment() != __alignment_::ZERO_PADDING {
        first = __begin;
    } else {
        // __buf contains [sign][prefix]data
        //                              ^ location of __first
        // The zero padding is done like:
        // - Write [sign][prefix]
        // - Write data right aligned with '0' as fill character.
        out_it = __copy::<__wrap_iter<*mut i8>>(__begin, first, out_it);
        __specs.set___alignment(__alignment_::RIGHT);
        __specs.__fill.__data[0] = b'0' as i8;
        let size = sub_wrap_iter_ptr_ptr::<i8>(first, __begin) as i32;
        __specs.__width = __specs.__width.wrapping_sub(size.min(__specs.__width));
    }
    if __specs.__std.__type != __type_::HEXADECIMAL_UPPER_CASE {
        return __write::<*mut i8>(first, last, format_context::out(__ctx), __specs);
    }
    __write_transformed(first, last, format_context::out(__ctx), __specs, Some(__hex_to_upper))
}

#[cfg(feature = "tests")]
rt::forward!(u128 as FormatIntegerU128: __format_integer(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications, __negative: bool) -> back_insert_iterator<__output_buffer> = __format_integer_with_negative_u128);
#[cfg(feature = "tests")]
rt::forward!(u32 as FormatIntegerU128: __format_integer(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications, __negative: bool) -> back_insert_iterator<__output_buffer> = __format_integer_with_negative_u32);
#[cfg(feature = "tests")]
rt::forward!(i128 as FormatInteger: __format_integer(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_integer_i128);
#[cfg(feature = "tests")]
rt::forward!(i32 as FormatInteger: __format_integer(__value: Self, __ctx: *mut format_context, __specs: __parsed_specifications) -> back_insert_iterator<__output_buffer> = __format_integer_i32);

pub static BOOL_STRINGS_TRUE: rt::Const<string_view> = rt::Const::new(string_view::of(c"true"));

pub static BOOL_STRINGS_FALSE: rt::Const<string_view> = rt::Const::new(string_view::of(c"false"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding_size_result {
    pub __before: usize,
    pub __after: usize,
}

#[inline]
pub unsafe fn __padding_size(__size: usize, __width: usize, __align: __alignment) -> __padding_size_result {
    let fill = __width.wrapping_sub(__size);
    match __align {
        __alignment_::ZERO_PADDING => {
            __libcpp_unreachable();
        }
        __alignment_::LEFT => return __padding_size_result { __before: 0, __after: fill },
        __alignment_::CENTER => {
            // The extra padding is divided per [format.string.std]/3
            // __before = floor(__fill, 2);
            // __after = ceil(__fill, 2);
            let before = fill / 2;
            let after = fill.wrapping_sub(before);
            return __padding_size_result { __before: before, __after: after };
        }
        __alignment_::DEFAULT | __alignment_::RIGHT => return __padding_size_result { __before: fill, __after: 0 },
        _ => {}
    }
    __libcpp_unreachable()
}

#[cfg(feature = "tests")]
pub unsafe fn __copy<_Iterator: Copy>(
    __first: _Iterator,
    __last: _Iterator,
    __out_it: back_insert_iterator<__output_buffer>,
) -> back_insert_iterator<__output_buffer>
where
    string_view: New<_Iterator>,
{
    crate::test_::shared::copies::lib::format::__copy(<string_view as New<_Iterator>>::new(__first, __last), __out_it)
}

pub trait New<_It>: Sized {
    unsafe fn new(__begin: _It, __end: _It) -> string_view;
}

#[cfg(feature = "tests")]
pub unsafe fn __write_with_size<T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
    __size: isize,
) -> back_insert_iterator<__output_buffer>
where
    __wrap_iter<T>: Cmp,
    string_view: New<__wrap_iter<T>>,
{
    rt::check!(
        le_2(<__wrap_iter<T> as Cmp>::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    crate::test_::shared::copies::lib::format::__write(
        <string_view as New<__wrap_iter<T>>>::new(__first, __last),
        __out_it,
        __specs,
        __size,
    )
}

pub trait Cmp: Sized {
    unsafe fn cmp(__x: Self, __y: Self) -> strong_ordering;
}

/// \overload
///
/// Calls the function above where \a __size = \a __last - \a __first.
#[cfg(feature = "tests")]
pub unsafe fn __write<T: Copy>(
    __first: __wrap_iter<T>,
    __last: __wrap_iter<T>,
    __out_it: back_insert_iterator<__output_buffer>,
    __specs: __parsed_specifications,
) -> back_insert_iterator<__output_buffer>
where
    __wrap_iter<T>: Cmp + Sub<T>,
    string_view: New<__wrap_iter<T>>,
{
    rt::check!(
        le_2(<__wrap_iter<T> as Cmp>::cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }),
        __libcpp_verbose_abort(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_with_size::<T>(__first, __last, __out_it, __specs, <__wrap_iter<T> as Sub<T>>::sub(__last, __first))
}

pub trait Sub<_Iter>: Sized {
    unsafe fn sub(__x: Self, __y: Self) -> isize;
}

pub type IndicConjunctBreakProperty = u8;
pub mod indic_conjunct_break_property {
    /// Values generated from the data files.
    pub const CONSONANT: u8 = 0;
    pub const EXTEND: u8 = 1;
    pub const LINKER: u8 = 2;
    /// The code unit has none of above properties.
    pub const NONE: u8 = 3;
}

/// The entries of the indic conjunct break property table.
///
/// The data is generated from
/// -  https://www.unicode.org/Public/UCD/latest/ucd/DerivedCoreProperties.txt
///
/// The data has 3 values
/// - bits [0, 1] The property. One of the values generated from the datafiles
///   of \ref __property
/// - bits [2, 10] The size of the range.
/// - bits [11, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
///
/// The 9 bits for the size allow a maximum range of 512 elements. Some ranges
/// in the Unicode tables are larger. They are stored in multiple consecutive
/// ranges in the data table. An alternative would be to store the sizes in a
/// separate 16-bit value. The original MSVC STL code had such an approach, but
/// this approach uses less space for the data and is about 4% faster in the
/// following benchmark.
/// libcxx/benchmarks/std_format_spec_string_unicode.bench.cpp
/// clang-format off
pub static ENTRIES_2: rt::Const<[u32; 403]> = rt::Const::new([
    0x001801bd, 0x00241819, 0x002c88b1, 0x002df801, 0x002e0805, 0x002e2005, 0x002e3801, 0x00308029, 0x00325851,
    0x00338001, 0x0036b019, 0x0036f815, 0x00373805, 0x0037500d, 0x00388801, 0x00398069, 0x003d3029, 0x003f5821,
    0x003fe801, 0x0040b00d, 0x0040d821, 0x00412809, 0x00414811, 0x0042c809, 0x0044b821, 0x0046505d, 0x0047187d,
    0x0048a890, 0x0049d001, 0x0049e001, 0x004a081d, 0x004a6802, 0x004a8819, 0x004ac01c, 0x004b1005, 0x004bc01c,
    0x004c0801, 0x004ca84c, 0x004d5018, 0x004d9000, 0x004db00c, 0x004de001, 0x004df001, 0x004e080d, 0x004e6802,
    0x004eb801, 0x004ee004, 0x004ef800, 0x004f1005, 0x004f8004, 0x004ff001, 0x00500805, 0x0051e001, 0x00520805,
    0x00523805, 0x00525809, 0x00528801, 0x00538005, 0x0053a801, 0x00540805, 0x0054a84c, 0x00555018, 0x00559004,
    0x0055a810, 0x0055e001, 0x00560811, 0x00563805, 0x00566802, 0x00571005, 0x0057c800, 0x0057d015, 0x00580801,
    0x0058a84c, 0x00595018, 0x00599004, 0x0059a810, 0x0059e001, 0x0059f005, 0x005a080d, 0x005a6802, 0x005aa809,
    0x005ae004, 0x005af800, 0x005b1005, 0x005b8800, 0x005c1001, 0x005df001, 0x005e0001, 0x005e6801, 0x005eb801,
    0x00600001, 0x00602001, 0x0060a84c, 0x0061503c, 0x0061e001, 0x0061f009, 0x00623009, 0x00625009, 0x00626802,
    0x0062a805, 0x0062c008, 0x00631005, 0x00640801, 0x0065e001, 0x0065f805, 0x00661001, 0x00663009, 0x0066500d,
    0x0066a805, 0x00671005, 0x00680005, 0x0068a894, 0x0069d805, 0x0069f001, 0x006a080d, 0x006a6802, 0x006ab801,
    0x006b1005, 0x006c0801, 0x006e5001, 0x006e7801, 0x006e9009, 0x006eb001, 0x006ef801, 0x00718801, 0x0071a019,
    0x0072381d, 0x00758801, 0x0075a021, 0x00764019, 0x0078c005, 0x0079a801, 0x0079b801, 0x0079c801, 0x007b8835,
    0x007c0011, 0x007c3005, 0x007c6829, 0x007cc88d, 0x007e3001, 0x0081680d, 0x00819015, 0x0081c805, 0x0081e805,
    0x0082c005, 0x0082f009, 0x0083880d, 0x00841001, 0x00842805, 0x00846801, 0x0084e801, 0x009ae809, 0x00b8900d,
    0x00b99009, 0x00ba9005, 0x00bb9005, 0x00bda005, 0x00bdb819, 0x00be3001, 0x00be4829, 0x00bee801, 0x00c05809,
    0x00c07801, 0x00c42805, 0x00c54801, 0x00c90009, 0x00c93805, 0x00c99001, 0x00c9c809, 0x00d0b805, 0x00d0d801,
    0x00d2b001, 0x00d2c019, 0x00d30001, 0x00d31001, 0x00d3281d, 0x00d39825, 0x00d3f801, 0x00d58079, 0x00d8000d,
    0x00d9a025, 0x00da1009, 0x00db5821, 0x00dc0005, 0x00dd100d, 0x00dd4015, 0x00df3001, 0x00df4005, 0x00df6801,
    0x00df7811, 0x00e1601d, 0x00e1b005, 0x00e68009, 0x00e6a031, 0x00e71019, 0x00e76801, 0x00e7a001, 0x00e7c005,
    0x00ee00fd, 0x01006801, 0x01068081, 0x01677809, 0x016bf801, 0x016f007d, 0x01815015, 0x0184c805, 0x0533780d,
    0x0533a025, 0x0534f005, 0x05378005, 0x05401001, 0x05403001, 0x05405801, 0x05412805, 0x05416001, 0x05462005,
    0x05470045, 0x0547f801, 0x0549301d, 0x054a3829, 0x054a9801, 0x054c0009, 0x054d9801, 0x054db00d, 0x054de005,
    0x054e0001, 0x054f2801, 0x05514815, 0x05518805, 0x0551a805, 0x05521801, 0x05526001, 0x0553e001, 0x05558001,
    0x05559009, 0x0555b805, 0x0555f005, 0x05560801, 0x05576005, 0x0557b001, 0x055f2801, 0x055f4001, 0x055f6801,
    0x07d8f001, 0x07f0003d, 0x07f1003d, 0x07fcf005, 0x080fe801, 0x08170001, 0x081bb011, 0x08500809, 0x08502805,
    0x0850600d, 0x0851c009, 0x0851f801, 0x08572805, 0x0869200d, 0x086b4811, 0x08755805, 0x0877e00d, 0x087a3029,
    0x087c100d, 0x08800801, 0x0881c039, 0x08838001, 0x08839805, 0x0883f809, 0x0885980d, 0x0885c805, 0x08861001,
    0x08880009, 0x08893811, 0x0889681d, 0x088b9801, 0x088c0005, 0x088db021, 0x088e0001, 0x088e480d, 0x088e7801,
    0x08917809, 0x0891a00d, 0x0891f001, 0x08920801, 0x0896f801, 0x0897181d, 0x08980005, 0x0899d805, 0x0899f001,
    0x089a0001, 0x089a6801, 0x089ab801, 0x089b3019, 0x089b8011, 0x089dc001, 0x089dd815, 0x089e1001, 0x089e2801,
    0x089e3809, 0x089e7009, 0x089e9001, 0x089f0805, 0x08a1c01d, 0x08a21009, 0x08a23001, 0x08a2f001, 0x08a58001,
    0x08a59815, 0x08a5d001, 0x08a5e801, 0x08a5f805, 0x08a61005, 0x08ad7801, 0x08ad900d, 0x08ade005, 0x08adf805,
    0x08aee005, 0x08b1981d, 0x08b1e801, 0x08b1f805, 0x08b55801, 0x08b56801, 0x08b5801d, 0x08b8e801, 0x08b8f801,
    0x08b9100d, 0x08b93811, 0x08c17821, 0x08c1c805, 0x08c98001, 0x08c9d80d, 0x08ca1801, 0x08cea00d, 0x08ced005,
    0x08cf0001, 0x08d00825, 0x08d19815, 0x08d1d80d, 0x08d23801, 0x08d28815, 0x08d2c809, 0x08d45031, 0x08d4c005,
    0x08e18019, 0x08e1c015, 0x08e1f801, 0x08e49055, 0x08e55019, 0x08e59005, 0x08e5a805, 0x08e98815, 0x08e9d001,
    0x08e9e005, 0x08e9f819, 0x08ea3801, 0x08ec8005, 0x08eca801, 0x08ecb801, 0x08f79805, 0x08f80005, 0x08f9b011,
    0x08fa0009, 0x08fad001, 0x09a20001, 0x09a23839, 0x0b08f02d, 0x0b096809, 0x0b578011, 0x0b598019, 0x0b7a7801,
    0x0b7c780d, 0x0b7f2001, 0x0b7f8005, 0x0de4e805, 0x0e7800b5, 0x0e798059, 0x0e8b2811, 0x0e8b6815, 0x0e8bd81d,
    0x0e8c2819, 0x0e8d500d, 0x0e921009, 0x0ed000d9, 0x0ed1d8c5, 0x0ed3a801, 0x0ed42001, 0x0ed4d811, 0x0ed50839,
    0x0f000019, 0x0f004041, 0x0f00d819, 0x0f011805, 0x0f013011, 0x0f047801, 0x0f098019, 0x0f157001, 0x0f17600d,
    0x0f27600d, 0x0f2f7005, 0x0f468019, 0x0f4a2019, 0x0f9fd811, 0x7001017d, 0x700803bd,
]);

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __indic_conjunct_break_get_property(__code_point: u32) -> IndicConjunctBreakProperty {
    // The algorithm searches for the upper bound of the range and, when found,
    // steps back one entry. This algorithm is used since the code point can be
    // anywhere in the range. After a lower bound is found the next step is to
    // compare whether the code unit is indeed in the range.
    //
    // Since the entry contains a code unit, size, and property the code point
    // being sought needs to be adjusted. Just shifting the code point to the
    // proper position doesn't work; suppose an entry has property 0, size 1,
    // and lower bound 3. This results in the entry 0x1810.
    // When searching for code point 3 it will search for 0x1800, find 0x1810
    // and moves to the previous entry. Thus the lower bound value will never
    // be found.
    // The simple solution is to set the bits belonging to the property and
    // size. Then the upper bound for code point 3 will return the entry after
    // 0x1810. After moving to the previous entry the algorithm arrives at the
    // correct entry.
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 403>(ENTRIES_2.p()),
            end_const::<u32, 403>(ENTRIES_2.p()),
            &((__code_point << 11) | 0x7ff),
        ),
        ENTRIES_2.p() as *const u32,
    );
    if i == 0 {
        return indic_conjunct_break_property::NONE;
    }
    i = i.wrapping_sub(1);
    let upper_bound = (*(ENTRIES_2.p() as *const u32).offset(i) >> 11)
        + ((*(ENTRIES_2.p() as *const u32).offset(i) >> 2) & 0b1_1111_1111);
    if __code_point <= upper_bound {
        return (*(ENTRIES_2.p() as *const u32).offset(i) & 3) as IndicConjunctBreakProperty;
    }
    indic_conjunct_break_property::NONE
}

#[inline]
pub unsafe fn __throw_invalid_option_format_error(__id: *const i8, __option: *const i8) -> ! {
    rt::temp!(t, string);
    rt::temp!(t_4, string);
    rt::temp!(t_3, string);
    rt::temp!(t_2, string);
    rt::temp!(t_5, string);
    add_str_string(
        t_5.p(),
        {
            add_str_string(
                t_2.p(),
                {
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    *t.p() = string::with_s(
                                        c"The format specifier for ".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                __id,
                            );
                            t_4.live()
                        },
                        c" does not allow the ".as_ptr(),
                    );
                    t_3.live()
                },
                __option,
            );
            t_2.live()
        },
        c" option".as_ptr(),
    );
    __throw_format_error(string::c_str(t_5.live()))
}

#[inline]
pub unsafe fn __throw_invalid_type_format_error(__id: *const i8) -> ! {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    add_str_string(
        t_3.p(),
        {
            add_str_string(
                t_2.p(),
                {
                    *t.p() = string::with_s(
                        c"The type option contains an invalid value for ".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                __id,
            );
            t_2.live()
        },
        c" formatting argument".as_ptr(),
    );
    __throw_format_error(string::c_str(t_3.live()))
}

#[cfg(feature = "tests")]
impl SubstituteArgIdClosure {
    #[inline]
    pub unsafe fn call<__arg_auto: Copy>(this: *const Self, __arg: __arg_auto) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        //
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }
}

#[cfg(feature = "tests")]
impl<__arg_auto: Copy> CallWithArgsAndArgs<__arg_auto, u32, __arg_auto, (), 0, 0, 0> for SubstituteArgIdClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, __arg: __arg_auto) -> u32 {
        SubstituteArgIdClosure::call::<__arg_auto>(this, __arg)
    }
}

/// These fields are a filter for which elements to parse.
///
/// They default to false so when a new field is added it needs to be opted in
/// explicitly.
#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct __fields {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __fields {
    #[inline(always)]
    pub unsafe fn __sign(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 1, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __zero_padding(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 2, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___zero_padding(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 3, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___precision(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 4, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: u16) {
        rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __type(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 5, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___type(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    /// Determines the valid values for fill.
    ///
    /// Originally the fill could be any character except { and }. Range-based
    /// formatters use the colon to mark the beginning of the
    /// underlying-format-spec. To avoid parsing ambiguities these formatter
    /// specializations prohibit the use of the colon as a fill character.
    #[inline(always)]
    pub unsafe fn __use_range_fill(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 6, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___use_range_fill(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __clear_brackets(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 7, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __consume_all(&self) -> u16 { rt::bits_get(&raw const self.bits_1, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___consume_all(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }
}

/// By not placing this constant in the formatter class it's not duplicated for
/// char and wchar_t.
pub const FIELDS_BOOL: __fields = __fields { bits_0: 48, bits_1: 1 };

pub const FIELDS_INTEGRAL: __fields = __fields { bits_0: 55, bits_1: 1 };

pub const FIELDS_FLOATING_POINT: __fields = __fields { bits_0: 63, bits_1: 1 };

pub const FIELDS_STRING: __fields = __fields { bits_0: 40, bits_1: 1 };

pub const FIELDS_POINTER: __fields = __fields { bits_0: 36, bits_1: 1 };

#[inline]
pub unsafe fn __create_type_mask(__t: __type) -> u32 {
    let shift = __t as u32;
    if shift == 0 {
        return 1;
    }
    if shift > 31 {
        __throw_format_error(c"The type does not fit in the mask".as_ptr());
    }
    (1i32 << shift) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __std {
    pub bits: u8,
    pub __type: __type,
}

impl __std {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) { rt::bits_set(&raw mut self.bits, 0, 3, value as u8) }

    #[inline(always)]
    pub unsafe fn __sign(&self) -> __sign { rt::bits_get(&raw const self.bits, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 6, 1, value as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __chrono {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __chrono {
    #[inline(always)]
    pub unsafe fn __alignment(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __locale_specific_form(&self) -> bool { rt::bits_get(&raw const self.bits_0, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __hour(&self) -> bool { rt::bits_get(&raw const self.bits_0, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year(&self) -> bool { rt::bits_get(&raw const self.bits_1, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name(&self) -> bool { rt::bits_get(&raw const self.bits_1, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 1, 1, value as u8) }
}

#[inline]
pub unsafe fn __process_display_type_string(__type: __type) {
    match __type {
        __type_::DEFAULT | __type_::STRING | __type_::DEBUG => {}
        _ => {
            __throw_format_error(
                c"The type option contains an invalid value for a string formatting argument".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn __process_display_type_pointer(__type: __type, __id: *const i8) {
    match __type {
        __type_::DEFAULT | __type_::POINTER_LOWER_CASE | __type_::POINTER_UPPER_CASE => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

/// Since a column width can be two it's possible that the requested column
/// width can't be achieved. Depending on the intended usage the policy can be
/// selected.
/// - When used as precision the maximum width may not be exceeded and the
///   result should be "rounded down" to the previous boundary.
/// - When used as a width we're done once the minimum is reached, but
///   exceeding is not an issue. Rounding down is an issue since that will
///   result in writing fill characters. Therefore the result needs to be
///   "rounded up".
pub type __column_width_rounding = i32;
pub mod __column_width_rounding_ {
    pub const DOWN: i32 = 0;
    pub const UP: i32 = 1;
}

// Unicode can be stored in several formats: UTF-8, UTF-16, and UTF-32.
// Depending on format the relation between the number of code units stored and
// the number of output columns differs. The first relation is the number of
// code units forming a code point. (The text assumes the code units are
// unsigned.)
// - UTF-8 The number of code units is between one and four. The first 127
//   Unicode code points match the ASCII character set. When the highest bit is
//   set it means the code point has more than one code unit.
// - UTF-16: The number of code units is between 1 and 2. When the first
//   code unit is in the range [0xd800,0xdfff) it means the code point uses two
//   code units.
// - UTF-32: The number of code units is always one.
//
// The code point to the number of columns is specified in
// [format.string.std]/11. This list might change in the future.
//
// Another thing to be taken into account is Grapheme clustering. This means
// that in some cases multiple code points are combined one element in the
// output. For example:
// - an ASCII character with a combined diacritical mark
// - an emoji with a skin tone modifier
// - a group of combined people emoji to create a family
// - a combination of flag emoji
//
// See also:
// - [format.string.general]/11
// - https://en.wikipedia.org/wiki/UTF-8#Encoding
// - https://en.wikipedia.org/wiki/UTF-16#U+D800_to_U+DFFF

#[inline]
pub unsafe fn __is_ascii(__c: u32) -> bool { __c < 0x80 }

pub type __alignment = u8;
pub mod __alignment_ {
    /// No alignment is set in the format string.
    pub const DEFAULT: u8 = 0;
    pub const LEFT: u8 = 1;
    pub const CENTER: u8 = 2;
    pub const RIGHT: u8 = 3;
    pub const ZERO_PADDING: u8 = 4;
}

pub type __sign = u8;
pub mod __sign_ {
    /// No sign is set in the format string.
    ///
    /// The sign isn't allowed for certain format-types. By using this value
    /// it's possible to detect whether or not the user explicitly set the sign
    /// flag. For formatting purposes it behaves the same as \ref __minus.
    pub const DEFAULT: u8 = 0;
    pub const MINUS: u8 = 1;
    pub const PLUS: u8 = 2;
    pub const SPACE: u8 = 3;
}

pub type __type = u8;
pub mod __type_ {
    pub const DEFAULT: u8 = 0;
    pub const STRING: u8 = 1;
    pub const BINARY_LOWER_CASE: u8 = 2;
    pub const BINARY_UPPER_CASE: u8 = 3;
    pub const OCTAL: u8 = 4;
    pub const DECIMAL: u8 = 5;
    pub const HEXADECIMAL_LOWER_CASE: u8 = 6;
    pub const HEXADECIMAL_UPPER_CASE: u8 = 7;
    pub const POINTER_LOWER_CASE: u8 = 8;
    pub const POINTER_UPPER_CASE: u8 = 9;
    pub const CHAR: u8 = 10;
    pub const HEXFLOAT_LOWER_CASE: u8 = 11;
    pub const HEXFLOAT_UPPER_CASE: u8 = 12;
    pub const SCIENTIFIC_LOWER_CASE: u8 = 13;
    pub const SCIENTIFIC_UPPER_CASE: u8 = 14;
    pub const FIXED_LOWER_CASE: u8 = 15;
    pub const FIXED_UPPER_CASE: u8 = 16;
    pub const GENERAL_LOWER_CASE: u8 = 17;
    pub const GENERAL_UPPER_CASE: u8 = 18;
    pub const DEBUG: u8 = 19;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point {
    pub __data: [i8; 4],
}

/// Helper struct for the result of a consume operation.
///
/// The status value for a correct code point is 0. This allows a valid value to
/// be used without masking.
/// When the decoding fails it know the number of code units affected. For the
/// current use-cases that value is not needed, therefore it is not stored.
/// The escape routine needs the number of code units for both a valid and
/// invalid character and keeps track of it itself. Doing it in this result
/// unconditionally would give some overhead when the value is unneeded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __consume_result {
    pub bits: u32,
}

impl __consume_result {
    /// When __status == __ok it contains the decoded code point.
    /// Else it contains the replacement character U+FFFD
    #[inline(always)]
    pub unsafe fn __code_point(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set___code_point(&mut self, value: u32) { rt::bits_set(&raw mut self.bits, 0, 31, value as u32) }

    #[inline(always)]
    pub unsafe fn __status(&self) -> ConsumeResultEnum {
        rt::bits_get(&raw const self.bits, 31, 1) as ConsumeResultEnum
    }

    #[inline(always)]
    pub unsafe fn set___status(&mut self, value: ConsumeResultEnum) {
        rt::bits_set(&raw mut self.bits, 31, 1, value as u32)
    }
}

pub type ConsumeResultEnum = u32;
impl __consume_result {
    /// Consumed a well-formed code point.
    pub const OK: ConsumeResultEnum = 0;
    /// Encountered invalid UTF-8
    pub const ERROR: ConsumeResultEnum = 1;
}

/// The error of a consume operation.
///
/// This sets the code point to the replacement character. This code point does
/// not participate in the grapheme clustering, so grapheme clustering code can
/// ignore the error status and always use the code point.
pub const CONSUME_RESULT_ERROR: __consume_result = __consume_result { bits: 2147549181 };

#[inline]
pub unsafe fn __is_surrogate(__value: u32) -> bool { __value >= 0xd800 && __value <= 0xdfff }

#[inline]
pub unsafe fn __is_code_point(__value: u32) -> bool { __value <= 0x10ffff }

/// UTF-8 specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point_view {
    pub __first: __wrap_iter<*const i8>,
    pub __last: __wrap_iter<*const i8>,
}

impl __code_point_view {
    #[inline]
    pub unsafe fn new(__first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) -> Self {
        Self { __first, __last }
    }

    #[inline]
    pub unsafe fn __at_end(this: *const Self) -> bool { eq_wrap_iter_wrap_iter::<i8>((*this).__first, (*this).__last) }

    #[inline]
    pub unsafe fn __position(self) -> __wrap_iter<*const i8> { self.__first }

    /// https://www.unicode.org/versions/latest/ch03.pdf#G7404
    /// Based on Table 3-7, Well-Formed UTF-8 Byte Sequences
    ///
    /// Code Points        First Byte Second Byte Third Byte Fourth Byte  Remarks
    /// U+0000..U+007F     00..7F                                         U+0000..U+007F 1 code unit range
    ///                    C0..C1     80..BF                              invalid overlong encoding
    /// U+0080..U+07FF     C2..DF     80..BF                              U+0080..U+07FF 2 code unit range
    ///                    E0         80..9F      80..BF                  invalid overlong encoding
    /// U+0800..U+0FFF     E0         A0..BF      80..BF                  U+0800..U+FFFF 3 code unit range
    /// U+1000..U+CFFF     E1..EC     80..BF      80..BF
    /// U+D000..U+D7FF     ED         80..9F      80..BF
    /// U+D800..U+DFFF     ED         A0..BF      80..BF                  invalid encoding of surrogate code point
    /// U+E000..U+FFFF     EE..EF     80..BF      80..BF
    ///                    F0         80..8F      80..BF     80..BF       invalid overlong encoding
    /// U+10000..U+3FFFF   F0         90..BF      80..BF     80..BF       U+10000..U+10FFFF 4 code unit range
    /// U+40000..U+FFFFF   F1..F3     80..BF      80..BF     80..BF
    /// U+100000..U+10FFFF F4         80..8F      80..BF     80..BF
    ///                    F4         90..BF      80..BF     80..BF       U+110000.. invalid code point range
    ///
    /// Unlike other parsers, these invalid entries are tested after decoding.
    /// - The parser always needs to consume these code units
    /// - The code is optimized for well-formed UTF-8
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __consume(this: *mut Self) -> __consume_result {
        // Based on the number of leading 1 bits the number of code units in the
        // code point can be determined. See
        // https://en.wikipedia.org/wiki/UTF-8#Encoding
        match countl_one(*(*this).__first.deref() as u8) {
            0 => {
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(
                        *__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 as u32
                    );
                    v.set___status(__consume_result::OK);
                    v
                };
            }
            2 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 2
                    || !__is_continuation((*this).__first.add(1), 1)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x1f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1 UTF-8 code unit.
                if value < 0x0080 {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            3 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 3
                    || !__is_continuation((*this).__first.add(1), 2)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x0f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1 or 2 UTF-8 code units.
                if value < 0x0800 {
                    return CONSUME_RESULT_ERROR;
                }
                // A surrogate value is always encoded in 3 UTF-8 code units.
                if __is_surrogate(value) {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            4 => 'switch: {
                if sub_wrap_iter::<i8>((*this).__last, (*this).__first) < 4
                    || !__is_continuation((*this).__first.add(1), 3)
                {
                    break 'switch;
                }
                let mut value =
                    (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 7) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                value <<= 6;
                value |= (*__wrap_iter::<*const i8>::post_inc(&raw mut (*this).__first, 0).deref() as u8 & 0x3f) as u32;
                // These values should be encoded in 1, 2, or 3 UTF-8 code units.
                if value < 0x10000 {
                    return CONSUME_RESULT_ERROR;
                }
                // A value too large is always encoded in 4 UTF-8 code units.
                if !__is_code_point(value) {
                    return CONSUME_RESULT_ERROR;
                }
                return {
                    let mut v = rt::room!(__consume_result);
                    v.bits = 0;
                    v.set___code_point(value);
                    v
                };
            }
            _ => {}
        }
        // An invalid number of leading ones can be garbage or a code unit in the
        // middle of a code point. By consuming one code unit the parser may get
        // "in sync" after a few code units.
        __wrap_iter::<*const i8>::inc(&raw mut (*this).__first);
        CONSUME_RESULT_ERROR
    }
}

/// State machine to implement the Extended Grapheme Cluster Boundary
///
/// The exact rules may change between Unicode versions.
/// This implements the extended rules see
/// https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __extended_grapheme_cluster_break {
    pub __prev_code_point: u32,
    pub __prev_property: __property,
    pub __active_rule: __extended_grapheme_cluster_break_rule,
    pub __gb11_emoji_state: GB11EmojiState,
    pub __gb9c_indic_conjunct_break_state: GB9cIndicConjunctBreakState,
}

pub type __extended_grapheme_cluster_break_rule = i32;
pub mod __extended_grapheme_cluster_break_rule_ {
    pub const NONE: i32 = 0;
    pub const GB9C_INDIC_CONJUNCT_BREAK: i32 = 1;
    pub const GB11_EMOJI: i32 = 2;
    pub const GB12_GB13_REGIONAL_INDICATOR: i32 = 3;
}

pub type GB11EmojiState = i32;
pub mod gb11_emoji_state {
    pub const EXTENDED_PICTOGRAPHIC: i32 = 0;
    pub const EXTEND: i32 = 1;
    pub const __ZWJ: i32 = 2;
}

pub type GB9cIndicConjunctBreakState = i32;
pub mod gb9c_indic_conjunct_break_state {
    pub const CONSONANT: i32 = 0;
    pub const LINKER: i32 = 1;
}

impl __extended_grapheme_cluster_break {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn new(__first_code_point: u32) -> Self {
        let mut this = Self {
            __prev_code_point: __first_code_point,
            __prev_property: __get_property(__first_code_point),
            __active_rule: __extended_grapheme_cluster_break_rule_::NONE,
            __gb11_emoji_state: gb11_emoji_state::EXTENDED_PICTOGRAPHIC,
            __gb9c_indic_conjunct_break_state: gb9c_indic_conjunct_break_state::CONSONANT,
        };
        // Initializes the active rule.
        if this.__prev_property == __property_::EXTENDED_PICTOGRAPHIC {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB11_EMOJI;
        } else if this.__prev_property == __property_::REGIONAL_INDICATOR {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR;
        } else if __indic_conjunct_break_get_property(__first_code_point) == indic_conjunct_break_property::CONSONANT {
            this.__active_rule = __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK;
        }
        this
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn call(this: *mut Self, __next_code_point: u32) -> bool {
        let next_property = __get_property(__next_code_point);
        let result = Self::__evaluate(this, __next_code_point, next_property);
        (*this).__prev_code_point = __next_code_point;
        (*this).__prev_property = next_property;
        result
    }

    /// The code point whose break propery are considered during the next
    /// evaluation cyle.
    #[inline]
    pub unsafe fn __current_code_point(this: *const Self) -> u32 { (*this).__prev_code_point }

    // The naming of the identifiers matches the Unicode standard.
    // NOLINTBEGIN(readability-identifier-naming)

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __evaluate(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        match (*this).__active_rule {
            __extended_grapheme_cluster_break_rule_::NONE => {
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK => {
                return Self::__evaluate_gb9c_indic_conjunct_break(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB11_EMOJI => {
                return Self::__evaluate_gb11_emoji(this, __next_code_point, __next_property);
            }
            __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR => {
                return Self::__evaluate_gb12_gb13_regional_indicator(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __evaluate_none(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        // *** Break at the start and end of text, unless the text is empty. ***

        // *** Do not break between a CR and LF. Otherwise, break before and after controls. ***
        // GB3
        if (*this).__prev_property == __property_::__CR && __next_property == __property_::__LF {
            return false;
        }
        // GB4
        if (*this).__prev_property == __property_::CONTROL
            || (*this).__prev_property == __property_::__CR
            || (*this).__prev_property == __property_::__LF
        {
            return true;
        }
        // GB5
        if __next_property == __property_::CONTROL
            || __next_property == __property_::__CR
            || __next_property == __property_::__LF
        {
            return true;
        }
        // *** Do not break Hangul syllable sequences. ***
        // GB6
        if (*this).__prev_property == __property_::__L
            && (__next_property == __property_::__L
                || __next_property == __property_::__V
                || __next_property == __property_::__LV
                || __next_property == __property_::__LVT)
        {
            return false;
        }
        // GB7
        if ((*this).__prev_property == __property_::__LV || (*this).__prev_property == __property_::__V)
            && (__next_property == __property_::__V || __next_property == __property_::__T)
        {
            return false;
        }
        // GB8
        if ((*this).__prev_property == __property_::__LVT || (*this).__prev_property == __property_::__T)
            && __next_property == __property_::__T
        {
            return false;
        }
        // *** Do not break before extending characters or ZWJ. ***
        if __next_property == __property_::EXTEND || __next_property == __property_::__ZWJ {
            // GB9
            return false;
        }
        // *** Do not break before SpacingMarks, or after Prepend characters. ***
        // GB9a
        if __next_property == __property_::SPACING_MARK {
            return false;
        }
        // GB9b
        if (*this).__prev_property == __property_::PREPEND {
            return false;
        }
        // *** Do not break within certain combinations with Indic_Conjunct_Break (InCB)=Linker. ***
        if __indic_conjunct_break_get_property(__next_code_point) == indic_conjunct_break_property::CONSONANT {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB9C_INDIC_CONJUNCT_BREAK;
            (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::CONSONANT;
            return true;
        }
        // *** Do not break within emoji modifier sequences or emoji zwj sequences. ***
        if __next_property == __property_::EXTENDED_PICTOGRAPHIC {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB11_EMOJI;
            (*this).__gb11_emoji_state = gb11_emoji_state::EXTENDED_PICTOGRAPHIC;
            return true;
        }
        // *** Do not break within emoji flag sequences ***

        // That is, do not break between regional indicator (RI) symbols if there
        // is an odd number of RI characters before the break point.
        if __next_property == __property_::REGIONAL_INDICATOR {
            // GB12 + GB13
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::GB12_GB13_REGIONAL_INDICATOR;
            return true;
        }
        // *** Otherwise, break everywhere. ***
        // GB999
        true
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __evaluate_gb9c_indic_conjunct_break(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        let break_ = __indic_conjunct_break_get_property(__next_code_point);
        if break_ == indic_conjunct_break_property::NONE {
            (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
            return Self::__evaluate_none(this, __next_code_point, __next_property);
        }
        match (*this).__gb9c_indic_conjunct_break_state {
            gb9c_indic_conjunct_break_state::CONSONANT => {
                if break_ == indic_conjunct_break_property::EXTEND {
                    return false;
                }
                if break_ == indic_conjunct_break_property::LINKER {
                    (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::LINKER;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            gb9c_indic_conjunct_break_state::LINKER => {
                if break_ == indic_conjunct_break_property::EXTEND {
                    return false;
                }
                if break_ == indic_conjunct_break_property::LINKER {
                    return false;
                }
                if break_ == indic_conjunct_break_property::CONSONANT {
                    (*this).__gb9c_indic_conjunct_break_state = gb9c_indic_conjunct_break_state::CONSONANT;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __evaluate_gb11_emoji(this: *mut Self, __next_code_point: u32, __next_property: __property) -> bool {
        let on = (*this).__gb11_emoji_state;
        match on {
            gb11_emoji_state::EXTENDED_PICTOGRAPHIC | gb11_emoji_state::EXTEND => {
                if on == gb11_emoji_state::EXTENDED_PICTOGRAPHIC {
                    if __next_property == __property_::EXTEND {
                        (*this).__gb11_emoji_state = gb11_emoji_state::EXTEND;
                        return false;
                    }
                }
                if __next_property == __property_::__ZWJ {
                    (*this).__gb11_emoji_state = gb11_emoji_state::__ZWJ;
                    return false;
                }
                if __next_property == __property_::EXTEND {
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            gb11_emoji_state::__ZWJ => {
                if __next_property == __property_::EXTENDED_PICTOGRAPHIC {
                    (*this).__gb11_emoji_state = gb11_emoji_state::EXTENDED_PICTOGRAPHIC;
                    return false;
                }
                (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
                return Self::__evaluate_none(this, __next_code_point, __next_property);
            }
            _ => {}
        }
        __libcpp_unreachable()
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn __evaluate_gb12_gb13_regional_indicator(
        this: *mut Self,
        __next_code_point: u32,
        __next_property: __property,
    ) -> bool {
        (*this).__active_rule = __extended_grapheme_cluster_break_rule_::NONE;
        if __next_property == __property_::REGIONAL_INDICATOR {
            return false;
        }
        Self::__evaluate_none(this, __next_code_point, __next_property)
    }
}

/// The entries of the characters with an estimated width of 2.
///
/// Contains the entries for [format.string.std]/12
///  -  Any code point with the East_Asian_Width="W" or East_Asian_Width="F"
///     Derived Extracted Property as described by UAX #44
/// - U+4DC0 - U+4DFF (Yijing Hexagram Symbols)
/// - U+1F300 - U+1F5FF (Miscellaneous Symbols and Pictographs)
/// - U+1F900 - U+1F9FF (Supplemental Symbols and Pictographs)
///
/// The data is generated from
/// - https://www.unicode.org/Public/UCD/latest/ucd/EastAsianWidth.txt
/// - The "overrides" in [format.string.std]/12
///
/// The format of EastAsianWidth.txt is two fields separated by a semicolon.
/// Field 0: Unicode code point value or range of code point values
/// Field 1: East_Asian_Width property, consisting of one of the following values:
///         "A", "F", "H", "N", "Na", "W"
///  - All code points, assigned or unassigned, that are not listed
///      explicitly are given the value "N".
///  - The unassigned code points in the following blocks default to "W":
///         CJK Unified Ideographs Extension A: U+3400..U+4DBF
///         CJK Unified Ideographs:             U+4E00..U+9FFF
///         CJK Compatibility Ideographs:       U+F900..U+FAFF
///  - All undesignated code points in Planes 2 and 3, whether inside or
///      outside of allocated blocks, default to "W":
///         Plane 2:                            U+20000..U+2FFFD
///         Plane 3:                            U+30000..U+3FFFD
///
/// The table is similar to the table
///  __extended_grapheme_custer_property_boundary::__entries
/// which explains the details of these classes. The only difference is this
/// table lacks a property, thus having more bits available for the size.
///
/// The maximum code point that has an estimated width of 2 is U+3FFFD. This
/// value can be encoded in 18 bits. Thus the upper 3 bits of the code point
/// are always 0. These 3 bits are used to enlarge the offset range. This
/// optimization reduces the table in Unicode 15 from 184 to 104 entries,
/// saving 320 bytes.
///
/// The data has 2 values:
/// - bits [0, 13] The size of the range, allowing 16384 elements.
/// - bits [14, 31] The lower bound code point of the range. The upper bound of
///   the range is lower bound + size.
pub static ENTRIES_3: rt::Const<[u32; 110]> = rt::Const::new([
    0x0440005f, 0x08c68001, 0x08ca4001, 0x08fa4003, 0x08fc0000, 0x08fcc000, 0x097f4001, 0x09850001, 0x098c0007,
    0x0992000b, 0x099fc000, 0x09a28005, 0x09a4c000, 0x09a84000, 0x09aa8001, 0x09af4001, 0x09b10001, 0x09b38000,
    0x09b50000, 0x09ba8000, 0x09bc8001, 0x09bd4000, 0x09be8000, 0x09bf4000, 0x09c14000, 0x09c28001, 0x09ca0000,
    0x09d30000, 0x09d38000, 0x09d4c002, 0x09d5c000, 0x09e54002, 0x09ec0000, 0x09efc000, 0x0ac6c001, 0x0ad40000,
    0x0ad54000, 0x0ba00019, 0x0ba6c058, 0x0bc000d5, 0x0bfc004e, 0x0c104055, 0x0c264066, 0x0c41402a, 0x0c4c405d,
    0x0c640055, 0x0c7bc02f, 0x0c880027, 0x0c943fff, 0x1c94323c, 0x29240036, 0x2a58001c, 0x2b002ba3, 0x3e4001ff,
    0x3f840009, 0x3f8c0022, 0x3f950012, 0x3f9a0003, 0x3fc0405f, 0x3ff80006, 0x5bf80004, 0x5bfc0001, 0x5c0017f7,
    0x620004d5, 0x633fc009, 0x6bfc0003, 0x6bfd4006, 0x6bff4001, 0x6c000122, 0x6c4c8000, 0x6c540002, 0x6c554000,
    0x6c590003, 0x6c5c018b, 0x74c00056, 0x74d80016, 0x7c010000, 0x7c33c000, 0x7c638000, 0x7c644009, 0x7c800002,
    0x7c84002b, 0x7c900008, 0x7c940001, 0x7c980005, 0x7cc0034f, 0x7da00045, 0x7db30000, 0x7db40002, 0x7db54002,
    0x7db70003, 0x7dbac001, 0x7dbd0008, 0x7df8000b, 0x7dfc0000, 0x7e4000ff, 0x7e9c000c, 0x7ea00009, 0x7ea3c037,
    0x7eb3800e, 0x7eb7c00a, 0x7ebc0008, 0x80003fff, 0x90003fff, 0xa0003fff, 0xb0003ffd, 0xc0003fff, 0xd0003fff,
    0xe0003fff, 0xf0003ffd,
]);

/// The upper bound entry of EastAsianWidth.txt.
///
/// Values greater than this value may have more than 18 significant bits.
/// They always have a width of 1. This property makes it possible to store
/// the table in its compact form.
pub const TABLE_UPPER_BOUND: u32 = 0x0003fffd;

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __estimated_width(__code_point: u32) -> i32 {
    // Since __table_upper_bound contains the unshifted range do the
    // comparison without shifting.
    if __code_point > TABLE_UPPER_BOUND {
        return 1;
    }
    // When the code-point is less than the first element in the table
    // the lookup is quite expensive. Since quite some scripts are in
    // that range, it makes sense to validate that first.
    // The std_format_spec_string_unicode benchmark gives a measurable
    // improvement.
    if __code_point < (*ENTRIES_3.p())[0] >> 14 {
        return 1;
    }
    let mut i: isize = rt::ptr_diff(
        algorithm::upper_bound::<*const u32, u32>(
            begin_const::<u32, 110>(ENTRIES_3.p()),
            end_const::<u32, 110>(ENTRIES_3.p()),
            &((__code_point << 14) | 0x3fff),
        ),
        ENTRIES_3.p() as *const u32,
    );
    if i == 0 {
        return 1;
    }
    i = i.wrapping_sub(1);
    let upper_bound =
        (*(ENTRIES_3.p() as *const u32).offset(i) >> 14) + (*(ENTRIES_3.p() as *const u32).offset(i) & 0x3fff);
    1 + (__code_point <= upper_bound) as i32
}

// Copyright 2023 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/configuration.cc, third_party/fuzztest/src/fuzztest/internal/configuration.h

use crate::imports::{FormatDuration, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::base::casts::implicit_cast_const_i8_ptr;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::{
    Check_EQImpl_usize_usize, Check_GEImpl_usize_usize, GetReferenceableValue_usize,
};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::{AlphaNum, StrCat};
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, InfiniteDuration};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::op_div_usize;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase_Duration, OperatorBase_TimeBudgetType, OperatorBase_bool, OperatorBase_optional_string,
    OperatorBase_string, OperatorBase_usize, OperatorBase_vector_string,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_Configuration, StatusOr_Duration, StatusOr_TimeBudgetType, StatusOr_bool, StatusOr_optional_string,
    StatusOr_string, StatusOr_usize, StatusOr_vector_string,
};
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, Status};

pub unsafe fn AbslParseFlag(text: string_view, mode: *mut TimeBudgetType, error: *mut string) -> bool {
    if op_eq_i8_char_traits_i8_1(text, string_view { __data_: c"per-test".as_ptr(), __size_: 8 }) {
        *mode = time_budget_type::kPerTest;
        return true;
    }
    if op_eq_i8_char_traits_i8_1(text, string_view { __data_: c"total".as_ptr(), __size_: 5 }) {
        *mode = time_budget_type::kTotal;
        return true;
    }
    string::op_assign_i8_ptr(error, c"unknown value for enumeration".as_ptr());
    false
}

pub unsafe fn ParseTimeBudgetType(ret: *mut StatusOr_TimeBudgetType, text: string_view) {
    let mut mode: TimeBudgetType = 0;
    let mut error = rt::room!(string);
    string::ctor(&raw mut error);
    let _error = rt::guard(&raw mut error);
    if !AbslParseFlag(text, &raw mut mode, &raw mut error) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                string::to_string_view(&raw const error),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    52,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_TimeBudgetType::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    StatusOr_TimeBudgetType::ctor_TimeBudgetType_0(ret, mode);
}

pub unsafe fn AbslUnparseFlag(ret: *mut string, mode: TimeBudgetType) {
    match mode {
        time_budget_type::kPerTest => {
            string::ctor_0(ret, c"per-test".as_ptr(), rt::zeroed!(allocator_i8));
        }
        time_budget_type::kTotal => {
            string::ctor_0(ret, c"total".as_ptr(), rt::zeroed!(allocator_i8));
        }
        _ => {
            rt::large!(t_1, AlphaNum);
            AlphaNum::ctor_TimeBudgetType(t_1, mode);
            StrCat(ret, t_1);
        }
    }
}

pub unsafe fn SpaceFor_bool(p1: *const bool) -> usize { size_of::<bool>() }

pub unsafe fn SpaceFor_usize(p1: *const usize) -> usize { size_of::<usize>() }

pub unsafe fn SpaceFor_string_view(str_: string_view) -> usize {
    SpaceFor_usize(&str_.__Cr_size_const_ed89c()).wrapping_add(str_.__Cr_size_const_ed89c())
}

pub unsafe fn SpaceFor_string(str_: *const string) -> usize { SpaceFor_string_view(string::to_string_view(str_)) }

pub unsafe fn SpaceFor_optional_string(obj: *const optional_string) -> usize {
    SpaceFor_bool(&__optional_storage_base_string::__Cr_has_value_const_df46b(
        &raw const (*obj).base.base.base.base.base,
    ))
    .wrapping_add(
        if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*obj).base.base.base.base.base) {
            SpaceFor_string(optional_string::__Cr_op_deref_const_87e88(obj))
        } else {
            0
        },
    )
}

pub unsafe fn SpaceFor_vector_string(vec: *const vector_string) -> usize {
    let mut space_for_strings: usize = 0;
    for str_ in rt::each(vector_string::__Cr_begin_const_912fb(vec).__i_, vector_string::__Cr_end_const_a4519(vec).__i_)
    {
        space_for_strings = space_for_strings.wrapping_add(SpaceFor_string(str_));
    }
    SpaceFor_usize(&vector_string::__Cr_size_const_b1cb9(vec)).wrapping_add(space_for_strings)
}

pub unsafe fn WriteIntegral_bool_void(out: *mut string, mut offset: usize, mut val: bool) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(out)),
            &GetReferenceableValue_usize(offset.wrapping_add(SpaceFor_bool(&raw const val))),
            c"out.size() >= offset + SpaceFor(val)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                102,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    rt::memcpy(
        string::data(out).add(offset) as *mut rt::c_void,
        &raw mut val as *const rt::c_void,
        SpaceFor_bool(&raw const val),
    );
    offset = offset.wrapping_add(SpaceFor_bool(&raw const val));
    offset
}

pub unsafe fn WriteIntegral_usize_void(out: *mut string, mut offset: usize, mut val: usize) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(out)),
            &GetReferenceableValue_usize(offset.wrapping_add(SpaceFor_usize(&raw const val))),
            c"out.size() >= offset + SpaceFor(val)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                102,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    rt::memcpy(
        string::data(out).add(offset) as *mut rt::c_void,
        &raw mut val as *const rt::c_void,
        SpaceFor_usize(&raw const val),
    );
    offset = offset.wrapping_add(SpaceFor_usize(&raw const val));
    offset
}

pub unsafe fn WriteString(out: *mut string, mut offset: usize, str_: string_view) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(out)),
            &GetReferenceableValue_usize(offset.wrapping_add(SpaceFor_string_view(str_))),
            c"out.size() >= offset + SpaceFor(str)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                109,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral_usize_void(out, offset, str_.__Cr_size_const_ed89c());
    rt::memcpy(
        string::data(out).add(offset) as *mut rt::c_void,
        str_.__Cr_data_const_6cc5d() as *const rt::c_void,
        str_.__Cr_size_const_ed89c(),
    );
    offset = offset.wrapping_add(str_.__Cr_size_const_ed89c());
    offset
}

pub unsafe fn WriteOptionalString(out: *mut string, mut offset: usize, str_: *const optional_string) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(out)),
            &GetReferenceableValue_usize(offset.wrapping_add(SpaceFor_optional_string(str_))),
            c"out.size() >= offset + SpaceFor(str)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                118,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral_bool_void(
        out,
        offset,
        __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*str_).base.base.base.base.base),
    );
    if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*str_).base.base.base.base.base) {
        offset = WriteString(out, offset, string::to_string_view(optional_string::__Cr_op_deref_const_87e88(str_)));
    }
    offset
}

pub unsafe fn WriteVectorOfStrings(out: *mut string, mut offset: usize, vec: *const vector_string) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(out)),
            &GetReferenceableValue_usize(offset.wrapping_add(SpaceFor_vector_string(vec))),
            c"out.size() >= offset + SpaceFor(vec)".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                128,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral_usize_void(out, offset, vector_string::__Cr_size_const_b1cb9(vec));
    for str_ in rt::each(vector_string::__Cr_begin_const_912fb(vec).__i_, vector_string::__Cr_end_const_a4519(vec).__i_)
    {
        offset = WriteString(out, offset, string::to_string_view(str_));
    }
    offset
}

pub unsafe fn Consume_bool_void(ret: *mut StatusOr_bool, buffer: *mut string_view) {
    let mut val: bool = false;
    if (*buffer).__Cr_size_const_ed89c() < SpaceFor_bool(&raw const val) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                string_view { __data_: c"Couldn't consume a value from a buffer.".as_ptr(), __size_: 39 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_bool::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).__Cr_data_const_6cc5d() as *const rt::c_void,
        SpaceFor_bool(&raw const val),
    );
    string_view::__Cr_remove_prefix_usize_12681(buffer, SpaceFor_bool(&raw const val));
    StatusOr_bool::ctor_bool_0(ret, val);
}

pub unsafe fn Consume_usize_void(ret: *mut StatusOr_usize, buffer: *mut string_view) {
    let mut val: usize = 0;
    if (*buffer).__Cr_size_const_ed89c() < SpaceFor_usize(&raw const val) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                string_view { __data_: c"Couldn't consume a value from a buffer.".as_ptr(), __size_: 39 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_usize::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).__Cr_data_const_6cc5d() as *const rt::c_void,
        SpaceFor_usize(&raw const val),
    );
    string_view::__Cr_remove_prefix_usize_12681(buffer, SpaceFor_usize(&raw const val));
    StatusOr_usize::ctor_usize_0(ret, val);
}

pub unsafe fn ConsumeString(ret: *mut StatusOr_string, buffer: *mut string_view) {
    let mut size = rt::room!(StatusOr_usize);
    Consume_usize_void(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !StatusOr_usize::ok(&raw const size) {
        {
            rt::temp!(t_1, Status);
            StatusOr_usize::status(t_1.p(), &raw mut size);
            StatusOr_string::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    if (*buffer).__Cr_size_const_ed89c() < *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize) {
        {
            rt::temp!(t_2, Status);
            InvalidArgumentError(
                t_2.p(),
                string_view { __data_: c"Couldn't consume a value from a buffer.".as_ptr(), __size_: 39 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    157,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_string::ctor_Status_0(ret, t_2.live());
        }
        return;
    }
    let mut str_ = rt::room!(string);
    string::ctor_i8_ptr(
        &raw mut str_,
        (*buffer).__Cr_data_const_6cc5d(),
        *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize),
        rt::zeroed!(allocator_i8),
    );
    let _str = rt::guard(&raw mut str_);
    string_view::__Cr_remove_prefix_usize_12681(
        buffer,
        *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize),
    );
    StatusOr_string::ctor_string_0(ret, &raw mut str_);
}

pub unsafe fn ConsumeOptionalString(ret: *mut StatusOr_optional_string, buffer: *mut string_view) {
    let mut has_value = rt::room!(StatusOr_bool);
    Consume_bool_void(&raw mut has_value, buffer);
    let _has_value = rt::guard(&raw mut has_value);
    if !StatusOr_bool::ok(&raw const has_value) {
        {
            rt::temp!(t_1, Status);
            StatusOr_bool::status(t_1.p(), &raw mut has_value);
            StatusOr_optional_string::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    if !*OperatorBase_bool::internal_statusor_op_deref_24ce3(&raw mut has_value as *mut OperatorBase_bool) {
        StatusOr_optional_string::ctor_nullopt_t_ref_0(ret, nullopt);
        return;
    }
    {
        rt::temp!(t_2, StatusOr_string);
        ConsumeString(t_2.p(), buffer);
        StatusOr_optional_string::ctor_string_0(ret, t_2.live());
    }
}

pub unsafe fn ConsumeVectorOfStrings(ret: *mut StatusOr_vector_string, buffer: *mut string_view) {
    let mut size = rt::room!(StatusOr_usize);
    Consume_usize_void(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !StatusOr_usize::ok(&raw const size) {
        {
            rt::temp!(t_1, Status);
            StatusOr_usize::status(t_1.p(), &raw mut size);
            StatusOr_vector_string::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    if (*buffer).__Cr_size_const_ed89c() < *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize) {
        {
            rt::temp!(t_2, Status);
            InvalidArgumentError(
                t_2.p(),
                string_view { __data_: c"Couldn't consume a value from a buffer.".as_ptr(), __size_: 39 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    176,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_vector_string::ctor_Status_0(ret, t_2.live());
        }
        return;
    }
    let mut vec = vector_string::__Cr_new_5aa64();
    let _vec = rt::guard(&raw mut vec);
    vector_string::__Cr_reserve_usize_5c159(
        &raw mut vec,
        *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize),
    );
    let mut i: usize = 0;
    while i < *OperatorBase_usize::op_deref(&raw mut size as *mut OperatorBase_usize) {
        {
            let mut str_ = rt::room!(StatusOr_string);
            ConsumeString(&raw mut str_, buffer);
            let _str = rt::guard(&raw mut str_);
            if !StatusOr_string::ok(&raw const str_) {
                {
                    rt::temp!(t_3, Status);
                    StatusOr_string::status(t_3.p(), &raw mut str_);
                    StatusOr_vector_string::ctor_Status_0(ret, t_3.live());
                }
                return;
            }
            vector_string::__Cr_push_back_string_ref_206d1(
                &raw mut vec,
                OperatorBase_string::internal_statusor_op_deref_d4927(&raw mut str_ as *mut OperatorBase_string),
            );
        }
        i = i.wrapping_add(1);
    }
    StatusOr_vector_string::ctor_vector_string_0(ret, &raw mut vec);
}

pub unsafe fn ParseDuration(ret: *mut StatusOr_Duration, duration: string_view) {
    let mut result = rt::room!(Duration);
    Duration::ctor(&raw mut result);
    if !crate::imports::ParseDuration(duration, &raw mut result) {
        {
            let mut t_3 = rt::room!(AlphaNum);
            let mut t_4 = rt::room!(AlphaNum);
            rt::temp!(t_2, string);
            rt::temp!(t_1, Status);
            InvalidArgumentError_string_void(
                t_1.p(),
                {
                    crate::imports::StrCat(
                        t_2.p(),
                        {
                            t_3 = AlphaNum::new(c"Couldn't parse a duration: ".as_ptr());
                            &raw const t_3
                        },
                        {
                            t_4 = AlphaNum::new_string_view(duration);
                            &raw const t_4
                        },
                    );
                    t_2.live()
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    191,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_Duration::ctor_Status_0(ret, t_1.live());
        }
        return;
    }
    StatusOr_Duration::ctor_Duration_0(ret, result);
}

impl Configuration {
    pub unsafe fn Serialize(ret: *mut string, this: *const Self) {
        let mut subprocess_cleanup_timeout_str = rt::room!(string);
        FormatDuration(&raw mut subprocess_cleanup_timeout_str, (*this).subprocess_cleanup_timeout);
        let _subprocess_cleanup_timeout_str = rt::guard(&raw mut subprocess_cleanup_timeout_str);
        let mut time_limit_per_input_str = rt::room!(string);
        FormatDuration(&raw mut time_limit_per_input_str, (*this).time_limit_per_input);
        let _time_limit_per_input_str = rt::guard(&raw mut time_limit_per_input_str);
        let mut time_limit_str = rt::room!(string);
        FormatDuration(&raw mut time_limit_str, (*this).time_limit);
        let _time_limit_str = rt::guard(&raw mut time_limit_str);
        let mut time_budget_type_str = rt::room!(string);
        AbslUnparseFlag(&raw mut time_budget_type_str, (*this).time_budget_type);
        let _time_budget_type_str = rt::guard(&raw mut time_budget_type_str);
        string::ctor(ret);
        let _out = rt::guard(ret);
        string::resize(
            ret,
            SpaceFor_string(&raw const (*this).corpus_database)
                .wrapping_add(SpaceFor_string(&raw const (*this).stats_root))
                .wrapping_add(SpaceFor_string(&raw const (*this).workdir_root))
                .wrapping_add(SpaceFor_string(&raw const (*this).binary_identifier))
                .wrapping_add(SpaceFor_vector_string(&raw const (*this).fuzz_tests))
                .wrapping_add(SpaceFor_vector_string(&raw const (*this).fuzz_tests_in_current_shard))
                .wrapping_add(SpaceFor_bool(&raw const (*this).continue_after_crash))
                .wrapping_add(SpaceFor_bool(&raw const (*this).reproduce_findings_as_separate_tests))
                .wrapping_add(SpaceFor_bool(&raw const (*this).replay_coverage_inputs))
                .wrapping_add(SpaceFor_bool(&raw const (*this).only_replay))
                .wrapping_add(SpaceFor_bool(&raw const (*this).update_corpus_database))
                .wrapping_add(SpaceFor_bool(&raw const (*this).replay_in_single_process))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).execution_id))
                .wrapping_add(SpaceFor_bool(&raw const (*this).print_subprocess_log))
                .wrapping_add(SpaceFor_string(&raw const subprocess_cleanup_timeout_str))
                .wrapping_add(SpaceFor_usize(&raw const (*this).stack_limit))
                .wrapping_add(SpaceFor_usize(&raw const (*this).rss_limit))
                .wrapping_add(SpaceFor_string(&raw const time_limit_per_input_str))
                .wrapping_add(SpaceFor_string(&raw const time_limit_str))
                .wrapping_add(SpaceFor_string(&raw const time_budget_type_str))
                .wrapping_add(SpaceFor_usize(&raw const (*this).jobs))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).centipede_command))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).crashing_input_to_reproduce))
                .wrapping_add(SpaceFor_usize(&raw const (*this).replay_crash_attempts))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).reproduction_command_template)),
        );
        let mut offset: usize = 0;
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).corpus_database));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).stats_root));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).workdir_root));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).binary_identifier));
        offset = WriteVectorOfStrings(ret, offset, &raw const (*this).fuzz_tests);
        offset = WriteVectorOfStrings(ret, offset, &raw const (*this).fuzz_tests_in_current_shard);
        offset = WriteIntegral_bool_void(ret, offset, (*this).continue_after_crash);
        offset = WriteIntegral_bool_void(ret, offset, (*this).reproduce_findings_as_separate_tests);
        offset = WriteIntegral_bool_void(ret, offset, (*this).replay_coverage_inputs);
        offset = WriteIntegral_bool_void(ret, offset, (*this).only_replay);
        offset = WriteIntegral_bool_void(ret, offset, (*this).update_corpus_database);
        offset = WriteIntegral_bool_void(ret, offset, (*this).replay_in_single_process);
        offset = WriteOptionalString(ret, offset, &raw const (*this).execution_id);
        offset = WriteIntegral_bool_void(ret, offset, (*this).print_subprocess_log);
        offset = WriteString(ret, offset, string::to_string_view(&raw const subprocess_cleanup_timeout_str));
        offset = WriteIntegral_usize_void(ret, offset, (*this).stack_limit);
        offset = WriteIntegral_usize_void(ret, offset, (*this).rss_limit);
        offset = WriteString(ret, offset, string::to_string_view(&raw const time_limit_per_input_str));
        offset = WriteString(ret, offset, string::to_string_view(&raw const time_limit_str));
        offset = WriteString(ret, offset, string::to_string_view(&raw const time_budget_type_str));
        offset = WriteIntegral_usize_void(ret, offset, (*this).jobs);
        offset = WriteOptionalString(ret, offset, &raw const (*this).centipede_command);
        offset = WriteOptionalString(ret, offset, &raw const (*this).crashing_input_to_reproduce);
        offset = WriteIntegral_usize_void(ret, offset, (*this).replay_crash_attempts);
        offset = WriteOptionalString(ret, offset, &raw const (*this).reproduction_command_template);
        loop {
            let absl_log_internal_check_op_result = Check_EQImpl_usize_usize(
                &GetReferenceableValue_usize(offset),
                &GetReferenceableValue_usize(string::size(ret)),
                c"offset == out.size()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                    248,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        _out.forget();
    }

    pub unsafe fn Deserialize(ret: *mut StatusOr_Configuration, serialized: string_view) {
        Configuration_Deserialize_Lambda::call(ret, &mut Configuration_Deserialize_Lambda { serialized });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration_Deserialize_Lambda {
    pub serialized: string_view,
}

impl Configuration_Deserialize_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut StatusOr_Configuration, this: *mut Self) {
        let mut corpus_database = rt::room!(StatusOr_string);
        ConsumeString(&raw mut corpus_database, &raw mut (*this).serialized);
        let _corpus_database = rt::guard(&raw mut corpus_database);
        if !StatusOr_string::ok(&raw const corpus_database) {
            {
                rt::temp!(t_1, Status);
                StatusOr_string::status(t_1.p(), &raw mut corpus_database);
                StatusOr_Configuration::ctor_Status_0(ret, t_1.live());
            }
            return;
        }
        let mut stats_root = rt::room!(StatusOr_string);
        ConsumeString(&raw mut stats_root, &raw mut (*this).serialized);
        let _stats_root = rt::guard(&raw mut stats_root);
        if !StatusOr_string::ok(&raw const stats_root) {
            {
                rt::temp!(t_2, Status);
                StatusOr_string::status(t_2.p(), &raw mut stats_root);
                StatusOr_Configuration::ctor_Status_0(ret, t_2.live());
            }
            return;
        }
        let mut workdir_root = rt::room!(StatusOr_string);
        ConsumeString(&raw mut workdir_root, &raw mut (*this).serialized);
        let _workdir_root = rt::guard(&raw mut workdir_root);
        if !StatusOr_string::ok(&raw const workdir_root) {
            {
                rt::temp!(t_3, Status);
                StatusOr_string::status(t_3.p(), &raw mut workdir_root);
                StatusOr_Configuration::ctor_Status_0(ret, t_3.live());
            }
            return;
        }
        let mut binary_identifier = rt::room!(StatusOr_string);
        ConsumeString(&raw mut binary_identifier, &raw mut (*this).serialized);
        let _binary_identifier = rt::guard(&raw mut binary_identifier);
        if !StatusOr_string::ok(&raw const binary_identifier) {
            {
                rt::temp!(t_4, Status);
                StatusOr_string::status(t_4.p(), &raw mut binary_identifier);
                StatusOr_Configuration::ctor_Status_0(ret, t_4.live());
            }
            return;
        }
        let mut fuzz_tests = rt::room!(StatusOr_vector_string);
        ConsumeVectorOfStrings(&raw mut fuzz_tests, &raw mut (*this).serialized);
        let _fuzz_tests = rt::guard(&raw mut fuzz_tests);
        if !StatusOr_vector_string::ok(&raw const fuzz_tests) {
            {
                rt::temp!(t_5, Status);
                StatusOr_vector_string::status(t_5.p(), &raw mut fuzz_tests);
                StatusOr_Configuration::ctor_Status_0(ret, t_5.live());
            }
            return;
        }
        let mut fuzz_tests_in_current_shard = rt::room!(StatusOr_vector_string);
        ConsumeVectorOfStrings(&raw mut fuzz_tests_in_current_shard, &raw mut (*this).serialized);
        let _fuzz_tests_in_current_shard = rt::guard(&raw mut fuzz_tests_in_current_shard);
        if !StatusOr_vector_string::ok(&raw const fuzz_tests_in_current_shard) {
            {
                rt::temp!(t_6, Status);
                StatusOr_vector_string::status(t_6.p(), &raw mut fuzz_tests_in_current_shard);
                StatusOr_Configuration::ctor_Status_0(ret, t_6.live());
            }
            return;
        }
        let mut continue_after_crash = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut continue_after_crash, &raw mut (*this).serialized);
        let _continue_after_crash = rt::guard(&raw mut continue_after_crash);
        if !StatusOr_bool::ok(&raw const continue_after_crash) {
            {
                rt::temp!(t_7, Status);
                StatusOr_bool::status(t_7.p(), &raw mut continue_after_crash);
                StatusOr_Configuration::ctor_Status_0(ret, t_7.live());
            }
            return;
        }
        let mut reproduce_findings_as_separate_tests = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut reproduce_findings_as_separate_tests, &raw mut (*this).serialized);
        let _reproduce_findings_as_separate_tests = rt::guard(&raw mut reproduce_findings_as_separate_tests);
        if !StatusOr_bool::ok(&raw const reproduce_findings_as_separate_tests) {
            {
                rt::temp!(t_8, Status);
                StatusOr_bool::status(t_8.p(), &raw mut reproduce_findings_as_separate_tests);
                StatusOr_Configuration::ctor_Status_0(ret, t_8.live());
            }
            return;
        }
        let mut replay_coverage_inputs = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut replay_coverage_inputs, &raw mut (*this).serialized);
        let _replay_coverage_inputs = rt::guard(&raw mut replay_coverage_inputs);
        if !StatusOr_bool::ok(&raw const replay_coverage_inputs) {
            {
                rt::temp!(t_9, Status);
                StatusOr_bool::status(t_9.p(), &raw mut replay_coverage_inputs);
                StatusOr_Configuration::ctor_Status_0(ret, t_9.live());
            }
            return;
        }
        let mut only_replay = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut only_replay, &raw mut (*this).serialized);
        let _only_replay = rt::guard(&raw mut only_replay);
        if !StatusOr_bool::ok(&raw const only_replay) {
            {
                rt::temp!(t_10, Status);
                StatusOr_bool::status(t_10.p(), &raw mut only_replay);
                StatusOr_Configuration::ctor_Status_0(ret, t_10.live());
            }
            return;
        }
        let mut update_corpus_database = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut update_corpus_database, &raw mut (*this).serialized);
        let _update_corpus_database = rt::guard(&raw mut update_corpus_database);
        if !StatusOr_bool::ok(&raw const update_corpus_database) {
            {
                rt::temp!(t_11, Status);
                StatusOr_bool::status(t_11.p(), &raw mut update_corpus_database);
                StatusOr_Configuration::ctor_Status_0(ret, t_11.live());
            }
            return;
        }
        let mut replay_in_single_process = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut replay_in_single_process, &raw mut (*this).serialized);
        let _replay_in_single_process = rt::guard(&raw mut replay_in_single_process);
        if !StatusOr_bool::ok(&raw const replay_in_single_process) {
            {
                rt::temp!(t_12, Status);
                StatusOr_bool::status(t_12.p(), &raw mut replay_in_single_process);
                StatusOr_Configuration::ctor_Status_0(ret, t_12.live());
            }
            return;
        }
        let mut execution_id = rt::room!(StatusOr_optional_string);
        ConsumeOptionalString(&raw mut execution_id, &raw mut (*this).serialized);
        let _execution_id = rt::guard(&raw mut execution_id);
        if !StatusOr_optional_string::ok(&raw const execution_id) {
            {
                rt::temp!(t_13, Status);
                StatusOr_optional_string::status(t_13.p(), &raw mut execution_id);
                StatusOr_Configuration::ctor_Status_0(ret, t_13.live());
            }
            return;
        }
        let mut print_subprocess_log = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut print_subprocess_log, &raw mut (*this).serialized);
        let _print_subprocess_log = rt::guard(&raw mut print_subprocess_log);
        if !StatusOr_bool::ok(&raw const print_subprocess_log) {
            {
                rt::temp!(t_14, Status);
                StatusOr_bool::status(t_14.p(), &raw mut print_subprocess_log);
                StatusOr_Configuration::ctor_Status_0(ret, t_14.live());
            }
            return;
        }
        let mut subprocess_cleanup_timeout_str = rt::room!(StatusOr_string);
        ConsumeString(&raw mut subprocess_cleanup_timeout_str, &raw mut (*this).serialized);
        let _subprocess_cleanup_timeout_str = rt::guard(&raw mut subprocess_cleanup_timeout_str);
        if !StatusOr_string::ok(&raw const subprocess_cleanup_timeout_str) {
            {
                rt::temp!(t_15, Status);
                StatusOr_string::status(t_15.p(), &raw mut subprocess_cleanup_timeout_str);
                StatusOr_Configuration::ctor_Status_0(ret, t_15.live());
            }
            return;
        }
        let mut stack_limit = rt::room!(StatusOr_usize);
        Consume_usize_void(&raw mut stack_limit, &raw mut (*this).serialized);
        let _stack_limit = rt::guard(&raw mut stack_limit);
        if !StatusOr_usize::ok(&raw const stack_limit) {
            {
                rt::temp!(t_16, Status);
                StatusOr_usize::status(t_16.p(), &raw mut stack_limit);
                StatusOr_Configuration::ctor_Status_0(ret, t_16.live());
            }
            return;
        }
        let mut rss_limit = rt::room!(StatusOr_usize);
        Consume_usize_void(&raw mut rss_limit, &raw mut (*this).serialized);
        let _rss_limit = rt::guard(&raw mut rss_limit);
        if !StatusOr_usize::ok(&raw const rss_limit) {
            {
                rt::temp!(t_17, Status);
                StatusOr_usize::status(t_17.p(), &raw mut rss_limit);
                StatusOr_Configuration::ctor_Status_0(ret, t_17.live());
            }
            return;
        }
        let mut time_limit_per_input_str = rt::room!(StatusOr_string);
        ConsumeString(&raw mut time_limit_per_input_str, &raw mut (*this).serialized);
        let _time_limit_per_input_str = rt::guard(&raw mut time_limit_per_input_str);
        if !StatusOr_string::ok(&raw const time_limit_per_input_str) {
            {
                rt::temp!(t_18, Status);
                StatusOr_string::status(t_18.p(), &raw mut time_limit_per_input_str);
                StatusOr_Configuration::ctor_Status_0(ret, t_18.live());
            }
            return;
        }
        let mut time_limit_str = rt::room!(StatusOr_string);
        ConsumeString(&raw mut time_limit_str, &raw mut (*this).serialized);
        let _time_limit_str = rt::guard(&raw mut time_limit_str);
        if !StatusOr_string::ok(&raw const time_limit_str) {
            {
                rt::temp!(t_19, Status);
                StatusOr_string::status(t_19.p(), &raw mut time_limit_str);
                StatusOr_Configuration::ctor_Status_0(ret, t_19.live());
            }
            return;
        }
        let mut time_budget_type_str = rt::room!(StatusOr_string);
        ConsumeString(&raw mut time_budget_type_str, &raw mut (*this).serialized);
        let _time_budget_type_str = rt::guard(&raw mut time_budget_type_str);
        if !StatusOr_string::ok(&raw const time_budget_type_str) {
            {
                rt::temp!(t_20, Status);
                StatusOr_string::status(t_20.p(), &raw mut time_budget_type_str);
                StatusOr_Configuration::ctor_Status_0(ret, t_20.live());
            }
            return;
        }
        let mut jobs = rt::room!(StatusOr_usize);
        Consume_usize_void(&raw mut jobs, &raw mut (*this).serialized);
        let _jobs = rt::guard(&raw mut jobs);
        if !StatusOr_usize::ok(&raw const jobs) {
            {
                rt::temp!(t_21, Status);
                StatusOr_usize::status(t_21.p(), &raw mut jobs);
                StatusOr_Configuration::ctor_Status_0(ret, t_21.live());
            }
            return;
        }
        let mut centipede_command = rt::room!(StatusOr_optional_string);
        ConsumeOptionalString(&raw mut centipede_command, &raw mut (*this).serialized);
        let _centipede_command = rt::guard(&raw mut centipede_command);
        if !StatusOr_optional_string::ok(&raw const centipede_command) {
            {
                rt::temp!(t_22, Status);
                StatusOr_optional_string::status(t_22.p(), &raw mut centipede_command);
                StatusOr_Configuration::ctor_Status_0(ret, t_22.live());
            }
            return;
        }
        let mut crashing_input_to_reproduce = rt::room!(StatusOr_optional_string);
        ConsumeOptionalString(&raw mut crashing_input_to_reproduce, &raw mut (*this).serialized);
        let _crashing_input_to_reproduce = rt::guard(&raw mut crashing_input_to_reproduce);
        if !StatusOr_optional_string::ok(&raw const crashing_input_to_reproduce) {
            {
                rt::temp!(t_23, Status);
                StatusOr_optional_string::status(t_23.p(), &raw mut crashing_input_to_reproduce);
                StatusOr_Configuration::ctor_Status_0(ret, t_23.live());
            }
            return;
        }
        let mut replay_crash_attempts = rt::room!(StatusOr_usize);
        Consume_usize_void(&raw mut replay_crash_attempts, &raw mut (*this).serialized);
        let _replay_crash_attempts = rt::guard(&raw mut replay_crash_attempts);
        if !StatusOr_usize::ok(&raw const replay_crash_attempts) {
            {
                rt::temp!(t_24, Status);
                StatusOr_usize::status(t_24.p(), &raw mut replay_crash_attempts);
                StatusOr_Configuration::ctor_Status_0(ret, t_24.live());
            }
            return;
        }
        let mut reproduction_command_template = rt::room!(StatusOr_optional_string);
        ConsumeOptionalString(&raw mut reproduction_command_template, &raw mut (*this).serialized);
        let _reproduction_command_template = rt::guard(&raw mut reproduction_command_template);
        if !StatusOr_optional_string::ok(&raw const reproduction_command_template) {
            {
                rt::temp!(t_25, Status);
                StatusOr_optional_string::status(t_25.p(), &raw mut reproduction_command_template);
                StatusOr_Configuration::ctor_Status_0(ret, t_25.live());
            }
            return;
        }
        if !(*this).serialized.__Cr_empty_const_13357() {
            {
                rt::temp!(t_26, Status);
                InvalidArgumentError(
                    t_26.p(),
                    string_view {
                        __data_: c"Buffer is not empty after consuming a serialized configuration.".as_ptr(),
                        __size_: 63,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        285,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                    ),
                );
                StatusOr_Configuration::ctor_Status_0(ret, t_26.live());
            }
            return;
        }
        let mut subprocess_cleanup_timeout = rt::room!(StatusOr_Duration);
        ParseDuration(
            &raw mut subprocess_cleanup_timeout,
            string::to_string_view(OperatorBase_string::internal_statusor_op_deref_5b75a(
                &raw mut subprocess_cleanup_timeout_str as *mut OperatorBase_string,
            )),
        );
        let _subprocess_cleanup_timeout = rt::guard(&raw mut subprocess_cleanup_timeout);
        if !StatusOr_Duration::ok(&raw const subprocess_cleanup_timeout) {
            {
                rt::temp!(t_27, Status);
                StatusOr_Duration::status(t_27.p(), &raw mut subprocess_cleanup_timeout);
                StatusOr_Configuration::ctor_Status_0(ret, t_27.live());
            }
            return;
        }
        let mut time_limit_per_input = rt::room!(StatusOr_Duration);
        ParseDuration(
            &raw mut time_limit_per_input,
            string::to_string_view(OperatorBase_string::internal_statusor_op_deref_5b75a(
                &raw mut time_limit_per_input_str as *mut OperatorBase_string,
            )),
        );
        let _time_limit_per_input = rt::guard(&raw mut time_limit_per_input);
        if !StatusOr_Duration::ok(&raw const time_limit_per_input) {
            {
                rt::temp!(t_28, Status);
                StatusOr_Duration::status(t_28.p(), &raw mut time_limit_per_input);
                StatusOr_Configuration::ctor_Status_0(ret, t_28.live());
            }
            return;
        }
        let mut time_limit = rt::room!(StatusOr_Duration);
        ParseDuration(
            &raw mut time_limit,
            string::to_string_view(OperatorBase_string::internal_statusor_op_deref_5b75a(
                &raw mut time_limit_str as *mut OperatorBase_string,
            )),
        );
        let _time_limit = rt::guard(&raw mut time_limit);
        if !StatusOr_Duration::ok(&raw const time_limit) {
            {
                rt::temp!(t_29, Status);
                StatusOr_Duration::status(t_29.p(), &raw mut time_limit);
                StatusOr_Configuration::ctor_Status_0(ret, t_29.live());
            }
            return;
        }
        let mut time_budget_type = rt::room!(StatusOr_TimeBudgetType);
        ParseTimeBudgetType(
            &raw mut time_budget_type,
            string::to_string_view(OperatorBase_string::internal_statusor_op_deref_5b75a(
                &raw mut time_budget_type_str as *mut OperatorBase_string,
            )),
        );
        let _time_budget_type = rt::guard(&raw mut time_budget_type);
        if !StatusOr_TimeBudgetType::ok(&raw const time_budget_type) {
            {
                rt::temp!(t_30, Status);
                StatusOr_TimeBudgetType::status(t_30.p(), &raw mut time_budget_type);
                StatusOr_Configuration::ctor_Status_0(ret, t_30.live());
            }
            return;
        }
        {
            rt::large_temp!(t_31, Configuration);
            let v_32 = t_31.p();
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).corpus_database,
                OperatorBase_string::internal_statusor_op_deref_d4927(
                    &raw mut corpus_database as *mut OperatorBase_string,
                ),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).stats_root,
                OperatorBase_string::internal_statusor_op_deref_d4927(&raw mut stats_root as *mut OperatorBase_string),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).workdir_root,
                OperatorBase_string::internal_statusor_op_deref_d4927(
                    &raw mut workdir_root as *mut OperatorBase_string,
                ),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).binary_identifier,
                OperatorBase_string::internal_statusor_op_deref_d4927(
                    &raw mut binary_identifier as *mut OperatorBase_string,
                ),
            );
            (*v_32).fuzz_tests = vector_string::__Cr_new_vector_string_ref_d24a5(
                OperatorBase_vector_string::internal_statusor_op_deref_7c683(
                    &raw mut fuzz_tests as *mut OperatorBase_vector_string,
                ),
            );
            (*v_32).fuzz_tests_in_current_shard = vector_string::__Cr_new_vector_string_ref_d24a5(
                OperatorBase_vector_string::internal_statusor_op_deref_7c683(
                    &raw mut fuzz_tests_in_current_shard as *mut OperatorBase_vector_string,
                ),
            );
            (*v_32).continue_after_crash = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut continue_after_crash as *mut OperatorBase_bool,
            );
            (*v_32).reproduce_findings_as_separate_tests = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut reproduce_findings_as_separate_tests as *mut OperatorBase_bool,
            );
            (*v_32).replay_coverage_inputs = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut replay_coverage_inputs as *mut OperatorBase_bool,
            );
            (*v_32).only_replay =
                *OperatorBase_bool::internal_statusor_op_deref_24ce3(&raw mut only_replay as *mut OperatorBase_bool);
            (*v_32).update_corpus_database = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut update_corpus_database as *mut OperatorBase_bool,
            );
            (*v_32).replay_in_single_process = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut replay_in_single_process as *mut OperatorBase_bool,
            );
            optional_string::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).execution_id,
                OperatorBase_optional_string::op_deref(&raw mut execution_id as *mut OperatorBase_optional_string),
            );
            (*v_32).print_subprocess_log = *OperatorBase_bool::internal_statusor_op_deref_24ce3(
                &raw mut print_subprocess_log as *mut OperatorBase_bool,
            );
            (*v_32).subprocess_cleanup_timeout =
                *OperatorBase_Duration::op_deref(&raw mut subprocess_cleanup_timeout as *mut OperatorBase_Duration);
            (*v_32).stack_limit = *OperatorBase_usize::op_deref(&raw mut stack_limit as *mut OperatorBase_usize);
            (*v_32).rss_limit = *OperatorBase_usize::op_deref(&raw mut rss_limit as *mut OperatorBase_usize);
            (*v_32).time_limit_per_input =
                *OperatorBase_Duration::op_deref(&raw mut time_limit_per_input as *mut OperatorBase_Duration);
            (*v_32).time_limit = *OperatorBase_Duration::op_deref(&raw mut time_limit as *mut OperatorBase_Duration);
            (*v_32).time_budget_type =
                *OperatorBase_TimeBudgetType::op_deref(&raw mut time_budget_type as *mut OperatorBase_TimeBudgetType);
            (*v_32).jobs = *OperatorBase_usize::op_deref(&raw mut jobs as *mut OperatorBase_usize);
            optional_string::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).centipede_command,
                OperatorBase_optional_string::op_deref(&raw mut centipede_command as *mut OperatorBase_optional_string),
            );
            optional_string::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).crashing_input_to_reproduce,
                OperatorBase_optional_string::op_deref(
                    &raw mut crashing_input_to_reproduce as *mut OperatorBase_optional_string,
                ),
            );
            (*v_32).replay_crash_attempts =
                *OperatorBase_usize::op_deref(&raw mut replay_crash_attempts as *mut OperatorBase_usize);
            optional_string::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).reproduction_command_template,
                OperatorBase_optional_string::op_deref(
                    &raw mut reproduction_command_template as *mut OperatorBase_optional_string,
                ),
            );
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_5058e(
                &raw mut (*v_32).preprocess_crash_reproducing,
                Configuration_Lambda { _empty: 0 },
            );
            StatusOr_Configuration::ctor_Configuration_0(ret, t_31.live());
        }
    }
}

impl Configuration {
    pub unsafe fn GetTimeLimitPerTest(this: *const Self) -> Duration {
        match (*this).time_budget_type {
            time_budget_type::kPerTest => (*this).time_limit,
            time_budget_type::kTotal => op_div_usize(
                (*this).time_limit,
                vector_string::__Cr_size_const_b1cb9(&raw const (*this).fuzz_tests_in_current_shard),
            ),
            _ => InfiniteDuration(),
        }
    }
}

pub type TimeBudgetType = i32;
pub mod time_budget_type {
    pub const kPerTest: i32 = 0;
    pub const kTotal: i32 = 1;
}

// The configuration of a fuzz test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration {
    // The location of the database that contains coverage, regression, and
    // crashing inputs for each test binary and fuzz test in the project (eg.,
    // ~/.cache/fuzztest).
    pub corpus_database: string,
    // The directory path to export stats with a layout similar to
    // `corpus_database`.
    pub stats_root: string,
    // The root directory for Centipede workdirs, with a layout similar to
    // `corpus_database`.
    pub workdir_root: string,
    // The identifier of the test binary in the corpus database (eg.,
    // relative/path/to/binary).
    pub binary_identifier: string,
    // The fuzz tests in the test binary.
    pub fuzz_tests: vector_string,
    // The fuzz tests in the current shard.
    pub fuzz_tests_in_current_shard: vector_string,
    // If set, continue after a crashing input is found.
    pub continue_after_crash: bool,
    // Generate separate TESTs that replay crashing inputs for the selected fuzz
    // tests.
    pub reproduce_findings_as_separate_tests: bool,
    // When working on a corpus database, a few steps can be performed for each
    // test:
    //   1. Replaying inputs from the database, by default the regression inputs
    //      will be used.
    //   2. Fuzzing with generated inputs, some of which trigger crashes.
    //   3. Updating the database with the coverage-increasing and crashing
    //      inputs.
    //
    // If set, coverage inputs are included for replaying.
    pub replay_coverage_inputs: bool,
    // If set, further steps are skipped after replaying.
    pub only_replay: bool,
    // If set, update the corpus database. In replay mode, the coverage inputs are
    // not updated regardless of this value.
    pub update_corpus_database: bool,
    // If set, replay without spawning subprocesses.
    pub replay_in_single_process: bool,
    // If set, will be used when working on a corpus database to resume
    // the progress in case the execution got interrupted.
    pub execution_id: optional_string,
    // If set, print log from subprocesses spawned by FuzzTest.
    pub print_subprocess_log: bool,
    // The timeout for cleaning up subprocesses spawned by FuzzTest.
    pub subprocess_cleanup_timeout: Duration,
    // Stack limit in bytes.
    pub stack_limit: usize,
    // RSS limit in bytes. Zero indicates no limit.
    pub rss_limit: usize,
    // Time limit per test input.
    pub time_limit_per_input: Duration,
    // Fuzzing or corpus replay time limit.
    pub time_limit: Duration,
    // Whether the time limit is for each test or for all tests in the binary.
    pub time_budget_type: TimeBudgetType,
    // The number of fuzzing jobs to run in parallel. Zero indicates that the
    // number of jobs is unspecified by the test binary.
    pub jobs: usize,
    // If set, the Centipede command to run in separate processes as the fuzzing
    // engine.
    pub centipede_command: optional_string,
    // When set, `FuzzTestFuzzer` replays only one input (no fuzzing is done).
    pub crashing_input_to_reproduce: optional_string,
    // Number of attempts to replay a crash input.
    pub replay_crash_attempts: usize,
    // A command template that could be used to replay a crashing input.
    // The reproduction command template must have the following place holders:
    // - $TEST_FILTER: for replaying only a subset of the tests in a binary.
    pub reproduction_command_template: optional_string,
    // Preprocessing step for reproducing crashing input.
    // Note: This field is not serialized and deserialized.
    // TODO(b/329709054): Consider eliminating the field.
    pub preprocess_crash_reproducing: __Cr_function_fn_d0930,
}

impl rt::Destroy for Configuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Configuration) { Configuration::dtor(this) }
}

impl Configuration {
    #[inline]
    pub unsafe fn internal_ctor_Configuration_ref_01bc5(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).corpus_database, &raw const (*p1).corpus_database);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).stats_root, &raw const (*p1).stats_root);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).workdir_root, &raw const (*p1).workdir_root);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).binary_identifier, &raw const (*p1).binary_identifier);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).fuzz_tests, &raw const (*p1).fuzz_tests);
        vector_string::__Cr_ctor_vector_string_ref_80f08(
            &raw mut (*this).fuzz_tests_in_current_shard,
            &raw const (*p1).fuzz_tests_in_current_shard,
        );
        (*this).continue_after_crash = (*p1).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*p1).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*p1).replay_coverage_inputs;
        (*this).only_replay = (*p1).only_replay;
        (*this).update_corpus_database = (*p1).update_corpus_database;
        (*this).replay_in_single_process = (*p1).replay_in_single_process;
        optional_string::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).execution_id,
            &raw const (*p1).execution_id,
        );
        (*this).print_subprocess_log = (*p1).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*p1).subprocess_cleanup_timeout;
        (*this).stack_limit = (*p1).stack_limit;
        (*this).rss_limit = (*p1).rss_limit;
        (*this).time_limit_per_input = (*p1).time_limit_per_input;
        (*this).time_limit = (*p1).time_limit;
        (*this).time_budget_type = (*p1).time_budget_type;
        (*this).jobs = (*p1).jobs;
        optional_string::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).centipede_command,
            &raw const (*p1).centipede_command,
        );
        optional_string::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw const (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        optional_string::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).reproduction_command_template,
            &raw const (*p1).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing =
            __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn internal_ctor_Configuration_ref_77277(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).corpus_database, &raw mut (*p1).corpus_database);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).stats_root, &raw mut (*p1).stats_root);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).workdir_root, &raw mut (*p1).workdir_root);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).binary_identifier, &raw mut (*p1).binary_identifier);
        (*this).fuzz_tests = vector_string::__Cr_new_vector_string_ref_d24a5(&raw mut (*p1).fuzz_tests);
        (*this).fuzz_tests_in_current_shard =
            vector_string::__Cr_new_vector_string_ref_d24a5(&raw mut (*p1).fuzz_tests_in_current_shard);
        (*this).continue_after_crash = (*p1).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*p1).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*p1).replay_coverage_inputs;
        (*this).only_replay = (*p1).only_replay;
        (*this).update_corpus_database = (*p1).update_corpus_database;
        (*this).replay_in_single_process = (*p1).replay_in_single_process;
        optional_string::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).execution_id,
            &raw mut (*p1).execution_id,
        );
        (*this).print_subprocess_log = (*p1).print_subprocess_log;
        (*this).subprocess_cleanup_timeout = (*p1).subprocess_cleanup_timeout;
        (*this).stack_limit = (*p1).stack_limit;
        (*this).rss_limit = (*p1).rss_limit;
        (*this).time_limit_per_input = (*p1).time_limit_per_input;
        (*this).time_limit = (*p1).time_limit;
        (*this).time_budget_type = (*p1).time_budget_type;
        (*this).jobs = (*p1).jobs;
        optional_string::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).centipede_command,
            &raw mut (*p1).centipede_command,
        );
        optional_string::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw mut (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        optional_string::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).reproduction_command_template,
            &raw mut (*p1).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing =
            __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::dtor(&raw mut (*this).preprocess_crash_reproducing);
        optional_string::dtor(&raw mut (*this).reproduction_command_template);
        optional_string::dtor(&raw mut (*this).crashing_input_to_reproduce);
        optional_string::dtor(&raw mut (*this).centipede_command);
        optional_string::dtor(&raw mut (*this).execution_id);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).fuzz_tests_in_current_shard);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).fuzz_tests);
        string::dtor(&raw mut (*this).binary_identifier);
        string::dtor(&raw mut (*this).workdir_root);
        string::dtor(&raw mut (*this).stats_root);
        string::dtor(&raw mut (*this).corpus_database);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration_Lambda {
    pub _empty: u8,
}

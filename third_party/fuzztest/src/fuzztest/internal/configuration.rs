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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0, __optional_storage_base_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::{
    Check_EQImpl_usize_usize, Check_GEImpl_usize_usize,
};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::{AlphaNum, StrCat};
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, InfiniteDuration};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::op_div_usize;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, OperatorBase_optional_string,
};
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_Configuration, StatusOr_Duration, StatusOr_ElementOfImplCorpusType, StatusOr_TimeBudgetType,
    StatusOr_bool, StatusOr_optional_string, StatusOr_string, StatusOr_vector_string,
};

/// To be used by ABSL_FLAG for parsing TimeBudgetType.
pub unsafe fn AbslParseFlag(
    text: basic_string_view<i8, char_traits_i8>,
    mode: *mut TimeBudgetType,
    error: *mut string,
) -> bool {
    if op_eq_i8_char_traits_i8_1(
        text,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"per-test".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        *mode = time_budget_type::kPerTest;
        return true;
    }
    if op_eq_i8_char_traits_i8_1(
        text,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"total".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) {
        *mode = time_budget_type::kTotal;
        return true;
    }
    string::op_assign_i8_ptr(error, c"unknown value for enumeration".as_ptr());
    false
}

/// Returns the TimeBudgetType from flag string values. Returns an error if the
/// string is not representing a valid TimeBudgetType.
pub unsafe fn ParseTimeBudgetType(ret: *mut StatusOr_TimeBudgetType, text: basic_string_view<i8, char_traits_i8>) {
    let mut mode: TimeBudgetType = 0;
    rt::local!(error, string);
    string::ctor(error);
    let _error = rt::guard(error);
    if !AbslParseFlag(text, &raw mut mode, error) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                string::to_string_view(error),
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    52,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_TimeBudgetType::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    StatusOr_TimeBudgetType::absl_ctor_T_442_15f49(ret, mode);
}

/// To be used by ABSL_FLAG for stringifying TimeBudgetType.
pub unsafe fn AbslUnparseFlag(ret: *mut string, mode: TimeBudgetType) {
    match mode {
        time_budget_type::kPerTest => {
            string::ctor_0(ret, c"per-test".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        time_budget_type::kTotal => {
            string::ctor_0(ret, c"total".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        _ => {
            rt::local!(t_1, AlphaNum);
            AlphaNum::ctor_TimeBudgetType(t_1, mode);
            StrCat(ret, t_1);
        }
    }
}

pub unsafe fn SpaceFor<T: Copy>(p1: *const T) -> usize { size_of::<T>() }

pub unsafe fn SpaceFor_string_view(str_: basic_string_view<i8, char_traits_i8>) -> usize {
    SpaceFor::<usize>(&str_.size()).wrapping_add(str_.size())
}

pub unsafe fn SpaceFor_string(str_: *const string) -> usize { SpaceFor_string_view(string::to_string_view(str_)) }

pub unsafe fn SpaceFor_optional_string(
    obj: *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
) -> usize {
    SpaceFor::<bool>(&__optional_storage_base_string::__Cr_has_value_const_c7ad7(
        &raw const (*obj).base.base.base.base.base,
    ))
    .wrapping_add(
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*obj).base.base.base.base.base) {
            SpaceFor_string(__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_const_09ebd(
                obj,
            ))
        } else {
            0
        },
    )
}

pub unsafe fn SpaceFor_vector_string(vec: *const vector_string) -> usize {
    let mut space_for_strings: usize = 0;
    for str_ in rt::each(vector_string::begin_const(vec).__i_, vector_string::end_const(vec).__i_) {
        space_for_strings = space_for_strings.wrapping_add(SpaceFor_string(str_));
    }
    SpaceFor::<usize>(&vector_string::size(vec)).wrapping_add(space_for_strings)
}

pub unsafe fn WriteIntegral<IntT: Copy>(out: *mut string, mut offset: usize, mut val: IntT) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &string::__Cr_size_const_a6eef(out),
            &offset.wrapping_add(SpaceFor::<IntT>(&raw const val)),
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
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    rt::memcpy(
        string::__Cr_data_2ff9e(out).add(offset) as *mut rt::c_void,
        &raw mut val as *const rt::c_void,
        SpaceFor::<IntT>(&raw const val),
    );
    offset = offset.wrapping_add(SpaceFor::<IntT>(&raw const val));
    offset
}

pub unsafe fn WriteString(out: *mut string, mut offset: usize, str_: basic_string_view<i8, char_traits_i8>) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &string::__Cr_size_const_a6eef(out),
            &offset.wrapping_add(SpaceFor_string_view(str_)),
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
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral::<usize>(out, offset, str_.size());
    rt::memcpy(
        string::__Cr_data_2ff9e(out).add(offset) as *mut rt::c_void,
        str_.data() as *const rt::c_void,
        str_.size(),
    );
    offset = offset.wrapping_add(str_.size());
    offset
}

pub unsafe fn WriteOptionalString(
    out: *mut string,
    mut offset: usize,
    str_: *const __Cr_optional_695cf<string, __optional_move_base_string_0>,
) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &string::__Cr_size_const_a6eef(out),
            &offset.wrapping_add(SpaceFor_optional_string(str_)),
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
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral::<bool>(
        out,
        offset,
        __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*str_).base.base.base.base.base),
    );
    if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*str_).base.base.base.base.base) {
        offset = WriteString(
            out,
            offset,
            string::to_string_view(
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_const_09ebd(str_),
            ),
        );
    }
    offset
}

pub unsafe fn WriteVectorOfStrings(out: *mut string, mut offset: usize, vec: *const vector_string) -> usize {
    loop {
        let absl_log_internal_check_op_result = Check_GEImpl_usize_usize(
            &string::__Cr_size_const_a6eef(out),
            &offset.wrapping_add(SpaceFor_vector_string(vec)),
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
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    offset = WriteIntegral::<usize>(out, offset, vector_string::size(vec));
    for str_ in rt::each(vector_string::begin_const(vec).__i_, vector_string::end_const(vec).__i_) {
        offset = WriteString(out, offset, string::to_string_view(str_));
    }
    offset
}

pub unsafe fn Consume_bool_void(ret: *mut StatusOr_bool, buffer: *mut basic_string_view<i8, char_traits_i8>) {
    let mut val = false;
    if (*buffer).size() < SpaceFor::<bool>(&raw const val) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size_: 39,
                    _of: std::marker::PhantomData,
                },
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
        (*buffer).data() as *const rt::c_void,
        SpaceFor::<bool>(&raw const val),
    );
    basic_string_view::<i8, char_traits_i8>::remove_prefix(buffer, SpaceFor::<bool>(&raw const val));
    StatusOr_bool::absl_ctor_T_442_07089(ret, val);
}

pub unsafe fn Consume_usize_void(
    ret: *mut StatusOr_ElementOfImplCorpusType,
    buffer: *mut basic_string_view<i8, char_traits_i8>,
) {
    let mut val: usize = 0;
    if (*buffer).size() < SpaceFor::<usize>(&raw const val) {
        {
            rt::temp!(t_1, Status);
            InvalidArgumentError(
                t_1.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size_: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    146,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_ElementOfImplCorpusType::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    rt::memcpy(
        &raw mut val as *mut rt::c_void,
        (*buffer).data() as *const rt::c_void,
        SpaceFor::<usize>(&raw const val),
    );
    basic_string_view::<i8, char_traits_i8>::remove_prefix(buffer, SpaceFor::<usize>(&raw const val));
    StatusOr_ElementOfImplCorpusType::absl_ctor_T_442_15f49(ret, val);
}

pub unsafe fn ConsumeString(ret: *mut StatusOr_string, buffer: *mut basic_string_view<i8, char_traits_i8>) {
    let mut size = rt::room!(StatusOr_ElementOfImplCorpusType);
    Consume_usize_void(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const size) {
        {
            rt::temp!(t_1, Status);
            StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_1.p(), &raw mut size);
            StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    if (*buffer).size()
        < *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>)
    {
        {
            rt::temp!(t_2, Status);
            InvalidArgumentError(
                t_2.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size_: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    157,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_string::absl_ctor_Status_ref_374_99855(ret, t_2.live());
        }
        return;
    }
    rt::local!(str_, string);
    string::ctor_i8_ptr(
        str_,
        (*buffer).data(),
        *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>),
        rt::zeroed!(allocator<i8>),
    );
    let _str = rt::guard(str_);
    basic_string_view::<i8, char_traits_i8>::remove_prefix(
        buffer,
        *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>),
    );
    StatusOr_string::ctor_string_0(ret, str_);
}

pub unsafe fn ConsumeOptionalString(
    ret: *mut StatusOr_optional_string,
    buffer: *mut basic_string_view<i8, char_traits_i8>,
) {
    let mut has_value = rt::room!(StatusOr_bool);
    Consume_bool_void(&raw mut has_value, buffer);
    let _has_value = rt::guard(&raw mut has_value);
    if !StatusOr_bool::absl_ok_const_85209(&raw const has_value) {
        {
            rt::temp!(t_1, Status);
            StatusOr_bool::absl_status_667df(t_1.p(), &raw mut has_value);
            StatusOr_optional_string::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    if !*OperatorBase::<bool>::internal_statusor_op_deref_24ce3(&raw mut has_value as *mut OperatorBase<bool>) {
        StatusOr_optional_string::ctor_nullopt_t_ref_0(ret, nullopt);
        return;
    }
    {
        rt::temp!(t_2, StatusOr_string);
        ConsumeString(t_2.p(), buffer);
        StatusOr_optional_string::ctor_string_0_StatusOr_string_ref(ret, t_2.live());
    }
}

pub unsafe fn ConsumeVectorOfStrings(
    ret: *mut StatusOr_vector_string,
    buffer: *mut basic_string_view<i8, char_traits_i8>,
) {
    let mut size = rt::room!(StatusOr_ElementOfImplCorpusType);
    Consume_usize_void(&raw mut size, buffer);
    let _size = rt::guard(&raw mut size);
    if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const size) {
        {
            rt::temp!(t_1, Status);
            StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_1.p(), &raw mut size);
            StatusOr_vector_string::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    if (*buffer).size()
        < *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>)
    {
        {
            rt::temp!(t_2, Status);
            InvalidArgumentError(
                t_2.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Couldn't consume a value from a buffer.".as_ptr(),
                    __size_: 39,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    176,
                    c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                ),
            );
            StatusOr_vector_string::absl_ctor_Status_ref_374_99855(ret, t_2.live());
        }
        return;
    }
    let mut vec = vector_string::new();
    let _vec = rt::guard(&raw mut vec);
    vector_string::__Cr_reserve_usize_4df19(
        &raw mut vec,
        *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>),
    );
    let mut i: usize = 0;
    while i < *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut size as *mut OperatorBase<usize>) {
        {
            rt::local!(str_, StatusOr_string);
            ConsumeString(str_, buffer);
            let _str = rt::guard(str_);
            if !StatusOr_string::absl_ok_const_2a577(str_) {
                {
                    rt::temp!(t_3, Status);
                    StatusOr_string::absl_status_97f4b(t_3.p(), str_);
                    StatusOr_vector_string::absl_ctor_Status_ref_374_99855(ret, t_3.live());
                }
                return;
            }
            vector_string::__Cr_push_back_string_ref_206d1(
                &raw mut vec,
                OperatorBase::<string>::internal_statusor_op_deref_8e5cd(str_ as *mut OperatorBase<string>),
            );
        }
        i = i.wrapping_add(1);
    }
    StatusOr_vector_string::absl_ctor_T_442_8166d(ret, &raw mut vec);
}

pub unsafe fn ParseDuration(ret: *mut StatusOr_Duration, duration: basic_string_view<i8, char_traits_i8>) {
    rt::local!(result, Duration);
    Duration::ctor(result);
    if !crate::imports::ParseDuration(duration, result) {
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
            StatusOr_Duration::absl_ctor_Status_ref_374_99855(ret, t_1.live());
        }
        return;
    }
    StatusOr_Duration::absl_ctor_T_442_15f49(ret, *result);
}

impl Configuration {
    pub unsafe fn Serialize(ret: *mut string, this: *const Self) {
        rt::local!(subprocess_cleanup_timeout_str, string);
        FormatDuration(subprocess_cleanup_timeout_str, (*this).subprocess_cleanup_timeout);
        let _subprocess_cleanup_timeout_str = rt::guard(subprocess_cleanup_timeout_str);
        rt::local!(time_limit_per_input_str, string);
        FormatDuration(time_limit_per_input_str, (*this).time_limit_per_input);
        let _time_limit_per_input_str = rt::guard(time_limit_per_input_str);
        rt::local!(time_limit_str, string);
        FormatDuration(time_limit_str, (*this).time_limit);
        let _time_limit_str = rt::guard(time_limit_str);
        rt::local!(time_budget_type_str, string);
        AbslUnparseFlag(time_budget_type_str, (*this).time_budget_type);
        let _time_budget_type_str = rt::guard(time_budget_type_str);
        string::ctor(ret);
        let _out = rt::guard(ret);
        string::__Cr_resize_usize_e5ae4(
            ret,
            SpaceFor_string(&raw const (*this).corpus_database)
                .wrapping_add(SpaceFor_string(&raw const (*this).stats_root))
                .wrapping_add(SpaceFor_string(&raw const (*this).workdir_root))
                .wrapping_add(SpaceFor_string(&raw const (*this).binary_identifier))
                .wrapping_add(SpaceFor_vector_string(&raw const (*this).fuzz_tests))
                .wrapping_add(SpaceFor_vector_string(&raw const (*this).fuzz_tests_in_current_shard))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).continue_after_crash))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).reproduce_findings_as_separate_tests))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).replay_coverage_inputs))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).only_replay))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).update_corpus_database))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).replay_in_single_process))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).execution_id))
                .wrapping_add(SpaceFor::<bool>(&raw const (*this).print_subprocess_log))
                .wrapping_add(SpaceFor_string(subprocess_cleanup_timeout_str))
                .wrapping_add(SpaceFor::<usize>(&raw const (*this).stack_limit))
                .wrapping_add(SpaceFor::<usize>(&raw const (*this).rss_limit))
                .wrapping_add(SpaceFor_string(time_limit_per_input_str))
                .wrapping_add(SpaceFor_string(time_limit_str))
                .wrapping_add(SpaceFor_string(time_budget_type_str))
                .wrapping_add(SpaceFor::<usize>(&raw const (*this).jobs))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).centipede_command))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).crashing_input_to_reproduce))
                .wrapping_add(SpaceFor::<usize>(&raw const (*this).replay_crash_attempts))
                .wrapping_add(SpaceFor_optional_string(&raw const (*this).reproduction_command_template)),
        );
        let mut offset: usize = 0;
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).corpus_database));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).stats_root));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).workdir_root));
        offset = WriteString(ret, offset, string::to_string_view(&raw const (*this).binary_identifier));
        offset = WriteVectorOfStrings(ret, offset, &raw const (*this).fuzz_tests);
        offset = WriteVectorOfStrings(ret, offset, &raw const (*this).fuzz_tests_in_current_shard);
        offset = WriteIntegral::<bool>(ret, offset, (*this).continue_after_crash);
        offset = WriteIntegral::<bool>(ret, offset, (*this).reproduce_findings_as_separate_tests);
        offset = WriteIntegral::<bool>(ret, offset, (*this).replay_coverage_inputs);
        offset = WriteIntegral::<bool>(ret, offset, (*this).only_replay);
        offset = WriteIntegral::<bool>(ret, offset, (*this).update_corpus_database);
        offset = WriteIntegral::<bool>(ret, offset, (*this).replay_in_single_process);
        offset = WriteOptionalString(ret, offset, &raw const (*this).execution_id);
        offset = WriteIntegral::<bool>(ret, offset, (*this).print_subprocess_log);
        offset = WriteString(ret, offset, string::to_string_view(subprocess_cleanup_timeout_str));
        offset = WriteIntegral::<usize>(ret, offset, (*this).stack_limit);
        offset = WriteIntegral::<usize>(ret, offset, (*this).rss_limit);
        offset = WriteString(ret, offset, string::to_string_view(time_limit_per_input_str));
        offset = WriteString(ret, offset, string::to_string_view(time_limit_str));
        offset = WriteString(ret, offset, string::to_string_view(time_budget_type_str));
        offset = WriteIntegral::<usize>(ret, offset, (*this).jobs);
        offset = WriteOptionalString(ret, offset, &raw const (*this).centipede_command);
        offset = WriteOptionalString(ret, offset, &raw const (*this).crashing_input_to_reproduce);
        offset = WriteIntegral::<usize>(ret, offset, (*this).replay_crash_attempts);
        offset = WriteOptionalString(ret, offset, &raw const (*this).reproduction_command_template);
        loop {
            let absl_log_internal_check_op_result = Check_EQImpl_usize_usize(
                &{ offset },
                &string::__Cr_size_const_a6eef(ret),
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
                    absl_log_internal_check_op_result,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        core::mem::forget(_out);
    }

    pub unsafe fn Deserialize(ret: *mut StatusOr_Configuration, serialized: basic_string_view<i8, char_traits_i8>) {
        Configuration_Deserialize_Lambda::call(ret, &mut Configuration_Deserialize_Lambda { serialized });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration_Deserialize_Lambda {
    pub serialized: basic_string_view<i8, char_traits_i8>,
}

impl Configuration_Deserialize_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut StatusOr_Configuration, this: *mut Self) {
        rt::local!(corpus_database, StatusOr_string);
        ConsumeString(corpus_database, &raw mut (*this).serialized);
        let _corpus_database = rt::guard(corpus_database);
        if !StatusOr_string::absl_ok_const_2a577(corpus_database) {
            {
                rt::temp!(t_1, Status);
                StatusOr_string::absl_status_97f4b(t_1.p(), corpus_database);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_1.live());
            }
            return;
        }
        rt::local!(stats_root, StatusOr_string);
        ConsumeString(stats_root, &raw mut (*this).serialized);
        let _stats_root = rt::guard(stats_root);
        if !StatusOr_string::absl_ok_const_2a577(stats_root) {
            {
                rt::temp!(t_2, Status);
                StatusOr_string::absl_status_97f4b(t_2.p(), stats_root);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_2.live());
            }
            return;
        }
        rt::local!(workdir_root, StatusOr_string);
        ConsumeString(workdir_root, &raw mut (*this).serialized);
        let _workdir_root = rt::guard(workdir_root);
        if !StatusOr_string::absl_ok_const_2a577(workdir_root) {
            {
                rt::temp!(t_3, Status);
                StatusOr_string::absl_status_97f4b(t_3.p(), workdir_root);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_3.live());
            }
            return;
        }
        rt::local!(binary_identifier, StatusOr_string);
        ConsumeString(binary_identifier, &raw mut (*this).serialized);
        let _binary_identifier = rt::guard(binary_identifier);
        if !StatusOr_string::absl_ok_const_2a577(binary_identifier) {
            {
                rt::temp!(t_4, Status);
                StatusOr_string::absl_status_97f4b(t_4.p(), binary_identifier);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_4.live());
            }
            return;
        }
        rt::local!(fuzz_tests, StatusOr_vector_string);
        ConsumeVectorOfStrings(fuzz_tests, &raw mut (*this).serialized);
        let _fuzz_tests = rt::guard(fuzz_tests);
        if !StatusOr_vector_string::absl_ok_const_2a577(fuzz_tests) {
            {
                rt::temp!(t_5, Status);
                StatusOr_vector_string::absl_status_97f4b(t_5.p(), fuzz_tests);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_5.live());
            }
            return;
        }
        rt::local!(fuzz_tests_in_current_shard, StatusOr_vector_string);
        ConsumeVectorOfStrings(fuzz_tests_in_current_shard, &raw mut (*this).serialized);
        let _fuzz_tests_in_current_shard = rt::guard(fuzz_tests_in_current_shard);
        if !StatusOr_vector_string::absl_ok_const_2a577(fuzz_tests_in_current_shard) {
            {
                rt::temp!(t_6, Status);
                StatusOr_vector_string::absl_status_97f4b(t_6.p(), fuzz_tests_in_current_shard);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_6.live());
            }
            return;
        }
        let mut continue_after_crash = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut continue_after_crash, &raw mut (*this).serialized);
        let _continue_after_crash = rt::guard(&raw mut continue_after_crash);
        if !StatusOr_bool::absl_ok_const_85209(&raw const continue_after_crash) {
            {
                rt::temp!(t_7, Status);
                StatusOr_bool::absl_status_667df(t_7.p(), &raw mut continue_after_crash);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_7.live());
            }
            return;
        }
        let mut reproduce_findings_as_separate_tests = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut reproduce_findings_as_separate_tests, &raw mut (*this).serialized);
        let _reproduce_findings_as_separate_tests = rt::guard(&raw mut reproduce_findings_as_separate_tests);
        if !StatusOr_bool::absl_ok_const_85209(&raw const reproduce_findings_as_separate_tests) {
            {
                rt::temp!(t_8, Status);
                StatusOr_bool::absl_status_667df(t_8.p(), &raw mut reproduce_findings_as_separate_tests);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_8.live());
            }
            return;
        }
        let mut replay_coverage_inputs = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut replay_coverage_inputs, &raw mut (*this).serialized);
        let _replay_coverage_inputs = rt::guard(&raw mut replay_coverage_inputs);
        if !StatusOr_bool::absl_ok_const_85209(&raw const replay_coverage_inputs) {
            {
                rt::temp!(t_9, Status);
                StatusOr_bool::absl_status_667df(t_9.p(), &raw mut replay_coverage_inputs);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_9.live());
            }
            return;
        }
        let mut only_replay = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut only_replay, &raw mut (*this).serialized);
        let _only_replay = rt::guard(&raw mut only_replay);
        if !StatusOr_bool::absl_ok_const_85209(&raw const only_replay) {
            {
                rt::temp!(t_10, Status);
                StatusOr_bool::absl_status_667df(t_10.p(), &raw mut only_replay);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_10.live());
            }
            return;
        }
        let mut update_corpus_database = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut update_corpus_database, &raw mut (*this).serialized);
        let _update_corpus_database = rt::guard(&raw mut update_corpus_database);
        if !StatusOr_bool::absl_ok_const_85209(&raw const update_corpus_database) {
            {
                rt::temp!(t_11, Status);
                StatusOr_bool::absl_status_667df(t_11.p(), &raw mut update_corpus_database);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_11.live());
            }
            return;
        }
        let mut replay_in_single_process = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut replay_in_single_process, &raw mut (*this).serialized);
        let _replay_in_single_process = rt::guard(&raw mut replay_in_single_process);
        if !StatusOr_bool::absl_ok_const_85209(&raw const replay_in_single_process) {
            {
                rt::temp!(t_12, Status);
                StatusOr_bool::absl_status_667df(t_12.p(), &raw mut replay_in_single_process);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_12.live());
            }
            return;
        }
        rt::local!(execution_id, StatusOr_optional_string);
        ConsumeOptionalString(execution_id, &raw mut (*this).serialized);
        let _execution_id = rt::guard(execution_id);
        if !StatusOr_optional_string::absl_ok_const_2a577(execution_id) {
            {
                rt::temp!(t_13, Status);
                StatusOr_optional_string::absl_status_97f4b(t_13.p(), execution_id);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_13.live());
            }
            return;
        }
        let mut print_subprocess_log = rt::room!(StatusOr_bool);
        Consume_bool_void(&raw mut print_subprocess_log, &raw mut (*this).serialized);
        let _print_subprocess_log = rt::guard(&raw mut print_subprocess_log);
        if !StatusOr_bool::absl_ok_const_85209(&raw const print_subprocess_log) {
            {
                rt::temp!(t_14, Status);
                StatusOr_bool::absl_status_667df(t_14.p(), &raw mut print_subprocess_log);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_14.live());
            }
            return;
        }
        rt::local!(subprocess_cleanup_timeout_str, StatusOr_string);
        ConsumeString(subprocess_cleanup_timeout_str, &raw mut (*this).serialized);
        let _subprocess_cleanup_timeout_str = rt::guard(subprocess_cleanup_timeout_str);
        if !StatusOr_string::absl_ok_const_2a577(subprocess_cleanup_timeout_str) {
            {
                rt::temp!(t_15, Status);
                StatusOr_string::absl_status_97f4b(t_15.p(), subprocess_cleanup_timeout_str);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_15.live());
            }
            return;
        }
        let mut stack_limit = rt::room!(StatusOr_ElementOfImplCorpusType);
        Consume_usize_void(&raw mut stack_limit, &raw mut (*this).serialized);
        let _stack_limit = rt::guard(&raw mut stack_limit);
        if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const stack_limit) {
            {
                rt::temp!(t_16, Status);
                StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_16.p(), &raw mut stack_limit);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_16.live());
            }
            return;
        }
        let mut rss_limit = rt::room!(StatusOr_ElementOfImplCorpusType);
        Consume_usize_void(&raw mut rss_limit, &raw mut (*this).serialized);
        let _rss_limit = rt::guard(&raw mut rss_limit);
        if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const rss_limit) {
            {
                rt::temp!(t_17, Status);
                StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_17.p(), &raw mut rss_limit);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_17.live());
            }
            return;
        }
        rt::local!(time_limit_per_input_str, StatusOr_string);
        ConsumeString(time_limit_per_input_str, &raw mut (*this).serialized);
        let _time_limit_per_input_str = rt::guard(time_limit_per_input_str);
        if !StatusOr_string::absl_ok_const_2a577(time_limit_per_input_str) {
            {
                rt::temp!(t_18, Status);
                StatusOr_string::absl_status_97f4b(t_18.p(), time_limit_per_input_str);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_18.live());
            }
            return;
        }
        rt::local!(time_limit_str, StatusOr_string);
        ConsumeString(time_limit_str, &raw mut (*this).serialized);
        let _time_limit_str = rt::guard(time_limit_str);
        if !StatusOr_string::absl_ok_const_2a577(time_limit_str) {
            {
                rt::temp!(t_19, Status);
                StatusOr_string::absl_status_97f4b(t_19.p(), time_limit_str);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_19.live());
            }
            return;
        }
        rt::local!(time_budget_type_str, StatusOr_string);
        ConsumeString(time_budget_type_str, &raw mut (*this).serialized);
        let _time_budget_type_str = rt::guard(time_budget_type_str);
        if !StatusOr_string::absl_ok_const_2a577(time_budget_type_str) {
            {
                rt::temp!(t_20, Status);
                StatusOr_string::absl_status_97f4b(t_20.p(), time_budget_type_str);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_20.live());
            }
            return;
        }
        let mut jobs = rt::room!(StatusOr_ElementOfImplCorpusType);
        Consume_usize_void(&raw mut jobs, &raw mut (*this).serialized);
        let _jobs = rt::guard(&raw mut jobs);
        if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const jobs) {
            {
                rt::temp!(t_21, Status);
                StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_21.p(), &raw mut jobs);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_21.live());
            }
            return;
        }
        rt::local!(centipede_command, StatusOr_optional_string);
        ConsumeOptionalString(centipede_command, &raw mut (*this).serialized);
        let _centipede_command = rt::guard(centipede_command);
        if !StatusOr_optional_string::absl_ok_const_2a577(centipede_command) {
            {
                rt::temp!(t_22, Status);
                StatusOr_optional_string::absl_status_97f4b(t_22.p(), centipede_command);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_22.live());
            }
            return;
        }
        rt::local!(crashing_input_to_reproduce, StatusOr_optional_string);
        ConsumeOptionalString(crashing_input_to_reproduce, &raw mut (*this).serialized);
        let _crashing_input_to_reproduce = rt::guard(crashing_input_to_reproduce);
        if !StatusOr_optional_string::absl_ok_const_2a577(crashing_input_to_reproduce) {
            {
                rt::temp!(t_23, Status);
                StatusOr_optional_string::absl_status_97f4b(t_23.p(), crashing_input_to_reproduce);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_23.live());
            }
            return;
        }
        let mut replay_crash_attempts = rt::room!(StatusOr_ElementOfImplCorpusType);
        Consume_usize_void(&raw mut replay_crash_attempts, &raw mut (*this).serialized);
        let _replay_crash_attempts = rt::guard(&raw mut replay_crash_attempts);
        if !StatusOr_ElementOfImplCorpusType::absl_ok_const_2a577(&raw const replay_crash_attempts) {
            {
                rt::temp!(t_24, Status);
                StatusOr_ElementOfImplCorpusType::absl_status_97f4b(t_24.p(), &raw mut replay_crash_attempts);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_24.live());
            }
            return;
        }
        rt::local!(reproduction_command_template, StatusOr_optional_string);
        ConsumeOptionalString(reproduction_command_template, &raw mut (*this).serialized);
        let _reproduction_command_template = rt::guard(reproduction_command_template);
        if !StatusOr_optional_string::absl_ok_const_2a577(reproduction_command_template) {
            {
                rt::temp!(t_25, Status);
                StatusOr_optional_string::absl_status_97f4b(t_25.p(), reproduction_command_template);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_25.live());
            }
            return;
        }
        if !(*this).serialized.empty() {
            {
                rt::temp!(t_26, Status);
                InvalidArgumentError(
                    t_26.p(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Buffer is not empty after consuming a serialized configuration.".as_ptr(),
                        __size_: 63,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        285,
                        c"../../third_party/fuzztest/src/fuzztest/internal/configuration.cc".as_ptr(),
                    ),
                );
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_26.live());
            }
            return;
        }
        rt::local!(subprocess_cleanup_timeout, StatusOr_Duration);
        ParseDuration(
            subprocess_cleanup_timeout,
            string::to_string_view(OperatorBase::<string>::internal_statusor_op_deref_a93c3(
                subprocess_cleanup_timeout_str as *mut OperatorBase<string>,
            )),
        );
        let _subprocess_cleanup_timeout = rt::guard(subprocess_cleanup_timeout);
        if !StatusOr_Duration::absl_ok_const_2a577(subprocess_cleanup_timeout) {
            {
                rt::temp!(t_27, Status);
                StatusOr_Duration::absl_status_97f4b(t_27.p(), subprocess_cleanup_timeout);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_27.live());
            }
            return;
        }
        rt::local!(time_limit_per_input, StatusOr_Duration);
        ParseDuration(
            time_limit_per_input,
            string::to_string_view(OperatorBase::<string>::internal_statusor_op_deref_a93c3(
                time_limit_per_input_str as *mut OperatorBase<string>,
            )),
        );
        let _time_limit_per_input = rt::guard(time_limit_per_input);
        if !StatusOr_Duration::absl_ok_const_2a577(time_limit_per_input) {
            {
                rt::temp!(t_28, Status);
                StatusOr_Duration::absl_status_97f4b(t_28.p(), time_limit_per_input);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_28.live());
            }
            return;
        }
        rt::local!(time_limit, StatusOr_Duration);
        ParseDuration(
            time_limit,
            string::to_string_view(OperatorBase::<string>::internal_statusor_op_deref_a93c3(
                time_limit_str as *mut OperatorBase<string>,
            )),
        );
        let _time_limit = rt::guard(time_limit);
        if !StatusOr_Duration::absl_ok_const_2a577(time_limit) {
            {
                rt::temp!(t_29, Status);
                StatusOr_Duration::absl_status_97f4b(t_29.p(), time_limit);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_29.live());
            }
            return;
        }
        rt::local!(time_budget_type, StatusOr_TimeBudgetType);
        ParseTimeBudgetType(
            time_budget_type,
            string::to_string_view(OperatorBase::<string>::internal_statusor_op_deref_a93c3(
                time_budget_type_str as *mut OperatorBase<string>,
            )),
        );
        let _time_budget_type = rt::guard(time_budget_type);
        if !StatusOr_TimeBudgetType::absl_ok_const_2a577(time_budget_type) {
            {
                rt::temp!(t_30, Status);
                StatusOr_TimeBudgetType::absl_status_97f4b(t_30.p(), time_budget_type);
                StatusOr_Configuration::absl_ctor_Status_ref_374_99855(ret, t_30.live());
            }
            return;
        }
        {
            rt::temp!(t_31, Configuration);
            let v_32 = t_31.p();
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).corpus_database,
                OperatorBase::<string>::internal_statusor_op_deref_8e5cd(corpus_database as *mut OperatorBase<string>),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).stats_root,
                OperatorBase::<string>::internal_statusor_op_deref_8e5cd(stats_root as *mut OperatorBase<string>),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).workdir_root,
                OperatorBase::<string>::internal_statusor_op_deref_8e5cd(workdir_root as *mut OperatorBase<string>),
            );
            string::__Cr_ctor_string_ref_c350e(
                &raw mut (*v_32).binary_identifier,
                OperatorBase::<string>::internal_statusor_op_deref_8e5cd(
                    binary_identifier as *mut OperatorBase<string>,
                ),
            );
            (*v_32).fuzz_tests =
                vector_string::__Cr_new_T_8c437(OperatorBase::<vector_string>::internal_statusor_op_deref_8e5cd(
                    fuzz_tests as *mut OperatorBase<vector_string>,
                ));
            (*v_32).fuzz_tests_in_current_shard =
                vector_string::__Cr_new_T_8c437(OperatorBase::<vector_string>::internal_statusor_op_deref_8e5cd(
                    fuzz_tests_in_current_shard as *mut OperatorBase<vector_string>,
                ));
            (*v_32).continue_after_crash = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut continue_after_crash as *mut OperatorBase<bool>,
            );
            (*v_32).reproduce_findings_as_separate_tests = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut reproduce_findings_as_separate_tests as *mut OperatorBase<bool>,
            );
            (*v_32).replay_coverage_inputs = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut replay_coverage_inputs as *mut OperatorBase<bool>,
            );
            (*v_32).only_replay = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut only_replay as *mut OperatorBase<bool>,
            );
            (*v_32).update_corpus_database = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut update_corpus_database as *mut OperatorBase<bool>,
            );
            (*v_32).replay_in_single_process = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut replay_in_single_process as *mut OperatorBase<bool>,
            );
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).execution_id,
                OperatorBase_optional_string::internal_statusor_op_deref_8e5cd(
                    execution_id as *mut OperatorBase_optional_string,
                ),
            );
            (*v_32).print_subprocess_log = *OperatorBase::<bool>::internal_statusor_op_deref_24ce3(
                &raw mut print_subprocess_log as *mut OperatorBase<bool>,
            );
            (*v_32).subprocess_cleanup_timeout = *OperatorBase::<Duration>::internal_statusor_op_deref_a93c3(
                subprocess_cleanup_timeout as *mut OperatorBase<Duration>,
            );
            (*v_32).stack_limit = *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(
                &raw mut stack_limit as *mut OperatorBase<usize>,
            );
            (*v_32).rss_limit = *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(
                &raw mut rss_limit as *mut OperatorBase<usize>,
            );
            (*v_32).time_limit_per_input = *OperatorBase::<Duration>::internal_statusor_op_deref_a93c3(
                time_limit_per_input as *mut OperatorBase<Duration>,
            );
            (*v_32).time_limit =
                *OperatorBase::<Duration>::internal_statusor_op_deref_a93c3(time_limit as *mut OperatorBase<Duration>);
            (*v_32).time_budget_type =
                *OperatorBase::<i32>::internal_statusor_op_deref_a93c3(time_budget_type as *mut OperatorBase<i32>);
            (*v_32).jobs =
                *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(&raw mut jobs as *mut OperatorBase<usize>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).centipede_command,
                OperatorBase_optional_string::internal_statusor_op_deref_8e5cd(
                    centipede_command as *mut OperatorBase_optional_string,
                ),
            );
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).crashing_input_to_reproduce,
                OperatorBase_optional_string::internal_statusor_op_deref_8e5cd(
                    crashing_input_to_reproduce as *mut OperatorBase_optional_string,
                ),
            );
            (*v_32).replay_crash_attempts = *OperatorBase::<usize>::internal_statusor_op_deref_a93c3(
                &raw mut replay_crash_attempts as *mut OperatorBase<usize>,
            );
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
                &raw mut (*v_32).reproduction_command_template,
                OperatorBase_optional_string::internal_statusor_op_deref_8e5cd(
                    reproduction_command_template as *mut OperatorBase_optional_string,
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
            time_budget_type::kTotal => {
                op_div_usize((*this).time_limit, vector_string::size(&raw const (*this).fuzz_tests_in_current_shard))
            }
            _ => InfiniteDuration(),
        }
    }
}

pub type TimeBudgetType = i32;
pub mod time_budget_type {
    pub const kPerTest: i32 = 0;
    pub const kTotal: i32 = 1;
}

/// The configuration of a fuzz test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration {
    /// The location of the database that contains coverage, regression, and
    /// crashing inputs for each test binary and fuzz test in the project (eg.,
    /// ~/.cache/fuzztest).
    pub corpus_database: string,
    /// The directory path to export stats with a layout similar to
    /// `corpus_database`.
    pub stats_root: string,
    /// The root directory for Centipede workdirs, with a layout similar to
    /// `corpus_database`.
    pub workdir_root: string,
    /// The identifier of the test binary in the corpus database (eg.,
    /// relative/path/to/binary).
    pub binary_identifier: string,
    /// The fuzz tests in the test binary.
    pub fuzz_tests: vector_string,
    /// The fuzz tests in the current shard.
    pub fuzz_tests_in_current_shard: vector_string,
    /// If set, continue after a crashing input is found.
    pub continue_after_crash: bool,
    /// Generate separate TESTs that replay crashing inputs for the selected fuzz
    /// tests.
    pub reproduce_findings_as_separate_tests: bool,
    /// When working on a corpus database, a few steps can be performed for each
    /// test:
    ///   1. Replaying inputs from the database, by default the regression inputs
    ///      will be used.
    ///   2. Fuzzing with generated inputs, some of which trigger crashes.
    ///   3. Updating the database with the coverage-increasing and crashing
    ///      inputs.
    ///
    /// If set, coverage inputs are included for replaying.
    pub replay_coverage_inputs: bool,
    /// If set, further steps are skipped after replaying.
    pub only_replay: bool,
    /// If set, update the corpus database. In replay mode, the coverage inputs are
    /// not updated regardless of this value.
    pub update_corpus_database: bool,
    /// If set, replay without spawning subprocesses.
    pub replay_in_single_process: bool,
    /// If set, will be used when working on a corpus database to resume
    /// the progress in case the execution got interrupted.
    pub execution_id: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    /// If set, print log from subprocesses spawned by FuzzTest.
    pub print_subprocess_log: bool,
    /// The timeout for cleaning up subprocesses spawned by FuzzTest.
    pub subprocess_cleanup_timeout: Duration,
    /// Stack limit in bytes.
    pub stack_limit: usize,
    /// RSS limit in bytes. Zero indicates no limit.
    pub rss_limit: usize,
    /// Time limit per test input.
    pub time_limit_per_input: Duration,
    /// Fuzzing or corpus replay time limit.
    pub time_limit: Duration,
    /// Whether the time limit is for each test or for all tests in the binary.
    pub time_budget_type: TimeBudgetType,
    /// The number of fuzzing jobs to run in parallel. Zero indicates that the
    /// number of jobs is unspecified by the test binary.
    pub jobs: usize,
    /// If set, the Centipede command to run in separate processes as the fuzzing
    /// engine.
    pub centipede_command: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    /// When set, `FuzzTestFuzzer` replays only one input (no fuzzing is done).
    pub crashing_input_to_reproduce: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    /// Number of attempts to replay a crash input.
    pub replay_crash_attempts: usize,
    /// A command template that could be used to replay a crashing input.
    /// The reproduction command template must have the following place holders:
    /// - $TEST_FILTER: for replaying only a subset of the tests in a binary.
    pub reproduction_command_template: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    /// Preprocessing step for reproducing crashing input.
    /// Note: This field is not serialized and deserialized.
    /// TODO(b/329709054): Consider eliminating the field.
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
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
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
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).centipede_command,
            &raw const (*p1).centipede_command,
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw const (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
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
        (*this).fuzz_tests = vector_string::__Cr_new_T_8c437(&raw mut (*p1).fuzz_tests);
        (*this).fuzz_tests_in_current_shard =
            vector_string::__Cr_new_T_8c437(&raw mut (*p1).fuzz_tests_in_current_shard);
        (*this).continue_after_crash = (*p1).continue_after_crash;
        (*this).reproduce_findings_as_separate_tests = (*p1).reproduce_findings_as_separate_tests;
        (*this).replay_coverage_inputs = (*p1).replay_coverage_inputs;
        (*this).only_replay = (*p1).only_replay;
        (*this).update_corpus_database = (*p1).update_corpus_database;
        (*this).replay_in_single_process = (*p1).replay_in_single_process;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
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
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).centipede_command,
            &raw mut (*p1).centipede_command,
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).crashing_input_to_reproduce,
            &raw mut (*p1).crashing_input_to_reproduce,
        );
        (*this).replay_crash_attempts = (*p1).replay_crash_attempts;
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_861b4(
            &raw mut (*this).reproduction_command_template,
            &raw mut (*p1).reproduction_command_template,
        );
        (*this).preprocess_crash_reproducing =
            __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).preprocess_crash_reproducing);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::dtor(&raw mut (*this).preprocess_crash_reproducing);
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(
            &raw mut (*this).reproduction_command_template,
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(
            &raw mut (*this).crashing_input_to_reproduce,
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(
            &raw mut (*this).centipede_command,
        );
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).execution_id);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).fuzz_tests_in_current_shard);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).fuzz_tests);
        string::__Cr_dtor_8796b(&raw mut (*this).binary_identifier);
        string::__Cr_dtor_8796b(&raw mut (*this).workdir_root);
        string::__Cr_dtor_8796b(&raw mut (*this).stats_root);
        string::__Cr_dtor_8796b(&raw mut (*this).corpus_database);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Configuration_Lambda {
    pub _empty: u8,
}

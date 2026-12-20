// Copyright 2024 Google LLC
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
// From third_party/fuzztest/src/fuzztest/fuzztest_macros.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{
    CUnescape, StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref,
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum, ctor_i8_ptr_i32_i8_ptr, op_shl, op_shl_string_view,
};
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_options::directory_options_;
use crate::lib::__filesystem::operations::is_directory;
use crate::lib::__filesystem::path::path;
use crate::lib::__filesystem::recursive_directory_iterator::{begin, end, op_ne, recursive_directory_iterator};
use crate::lib::__functional::function::__Cr_function_fn_b280d;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_string, vector_tuple_string};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::{
    ConvertibleToStringView, SplitIterator_77b5, Splitter_ByChar_AllowEmpty_string_view,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::StrSplit_i8;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::Runtime;
use rt::offset_of;

pub unsafe fn ParseDictionaryEntry(ret: *mut StatusOr<basic_string<i8>>, entry: basic_string_view<i8, char_traits_i8>) {
    // We can't use absl::CUnescape directly on the string, because it assumes hex
    // codes can have more than 2 digits, which is not the case here. "\x41BC" is
    // a valid entry that should be unescaped to "ABC", but absl::CUnescape will
    // fail as it will interpret it as a 4-digit hex code, which does not fit
    // into a single byte.
    // We unescape "\\", "\"", as well as each 2-digit hex codes (e.g. "\xab").
    rt::local!(parsed_entry, basic_string<i8>);
    <basic_string<i8>>::ctor(parsed_entry);
    let _parsed_entry = rt::guard(parsed_entry);
    let mut i: i32 = 0;
    while (i as usize) < entry.size() {
        if *entry.op_index(i as usize) != 92 {
            // Handle unescaped character
            <basic_string<i8>>::push_back(parsed_entry, *entry.op_index(i as usize));
            i = i.wrapping_add(1);
        } else if (i.wrapping_add(1) as usize) < entry.size()
            && (*entry.op_index(i.wrapping_add(1) as usize) == 92
                || *entry.op_index(i.wrapping_add(1) as usize) as u8 == b'"')
        {
            // Handle \\ and \"
            <basic_string<i8>>::push_back(parsed_entry, *entry.op_index(i.wrapping_add(1) as usize));
            i = i.wrapping_add(2);
        } else if (i.wrapping_add(3) as usize) < entry.size()
            && *entry.op_index(i.wrapping_add(1) as usize) as u8 == b'x'
        {
            // Handle \xHH escape sequence
            rt::local!(unescaped_hex, basic_string<i8>);
            <basic_string<i8>>::ctor(unescaped_hex);
            let _unescaped_hex = rt::guard(unescaped_hex);
            rt::local!(error, basic_string<i8>);
            <basic_string<i8>>::ctor(error);
            let _error = rt::guard(error);
            if !CUnescape(entry.__Cr_substr_usize_usize_const_620df(i as usize, 4), unescaped_hex, error) {
                {
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    let mut t_6 = rt::room!(AlphaNum);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Status);
                    InvalidArgumentError_string_void(
                        t_1.p(),
                        {
                            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                                t_2.p(),
                                {
                                    t_3 = AlphaNum::new(c"Could not unescape ".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = AlphaNum::new_string_view(
                                        entry.__Cr_substr_usize_usize_const_620df(i as usize, 4),
                                    );
                                    &raw const t_4
                                },
                                {
                                    t_5 = AlphaNum::new(c": ".as_ptr());
                                    &raw const t_5
                                },
                                {
                                    t_6 = AlphaNum::new_allocator_i8(error);
                                    &raw const t_6
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            62,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            if <basic_string<i8>>::__Cr_size_const_a6eef(unescaped_hex) != 1 {
                {
                    let mut t_9 = rt::room!(AlphaNum);
                    let mut t_10 = rt::room!(AlphaNum);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, Status);
                    InvalidArgumentError_string_void(
                        t_7.p(),
                        {
                            StrCat(
                                t_8.p(),
                                {
                                    t_9 = AlphaNum::new(c"Could not unescape ".as_ptr());
                                    &raw const t_9
                                },
                                {
                                    t_10 = AlphaNum::new_string_view(
                                        entry.__Cr_substr_usize_usize_const_620df(i as usize, 4),
                                    );
                                    &raw const t_10
                                },
                            );
                            t_8.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_7.live());
                }
                return;
            }
            <basic_string<i8>>::append_string_ref(parsed_entry, unescaped_hex);
            i = i.wrapping_add(4);
        } else {
            // No other escape sequences are allowed.
            {
                let mut t_13 = rt::room!(AlphaNum);
                let mut t_14 = rt::room!(AlphaNum);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, Status);
                InvalidArgumentError_string_void(
                    t_11.p(),
                    {
                        StrCat(
                            t_12.p(),
                            {
                                t_13 = AlphaNum::new(c"Invalid escape sequence in dictionary entry: ".as_ptr());
                                &raw const t_13
                            },
                            {
                                t_14 =
                                    AlphaNum::new_string_view(entry.__Cr_substr_usize_usize_const_620df(i as usize, 2));
                                &raw const t_14
                            },
                        );
                        t_12.live()
                    },
                    SourceLocation::current(
                        rt::zeroed!(SourceLocation_PrivateTag),
                        72,
                        c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                    ),
                );
                <StatusOr<basic_string<i8>>>::absl_ctor_Status_ref_374_99855(ret, t_11.live());
            }
            return;
        }
    }
    <StatusOr<basic_string<i8>>>::ctor_string_0(ret, parsed_entry);
}

/// Reads files from the directory `dir` recursively. Returns the content strings
/// as a vector usable by .WithSeeds().
///
/// Example:
///
///   void MyThingNeverCrashes(const std::string& s) {
///     DoThingsWith(s);
///   }
///   FUZZ_TEST(MySuite, MyThingNeverCrashes)
///     .WithSeeds(ReadFilesFromDirectory(kCorpusPath));
///
pub unsafe fn ReadFilesFromDirectory(ret: *mut vector_tuple_string, dir: basic_string_view<i8, char_traits_i8>) {
    {
        rt::temp!(t_1, __Cr_function_fn_b280d);
        __Cr_function_fn_b280d::__Cr_ctor_Lambda_void_Lambda_647_9df9b(
            t_1.p(),
            ReadFilesFromDirectory_Lambda { _empty: 0 },
        );
        ReadFilesFromDirectory_function_fn(ret, dir, t_1.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadFilesFromDirectory_Lambda {
    pub _empty: u8,
}

impl ReadFilesFromDirectory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: basic_string_view<i8, char_traits_i8>) -> bool { true }
}

/// Reads files from the directory `dir` recursively, if the file name matches
/// the `filter` function. Returns the content strings as a vector usable by
/// .WithSeeds().
///
/// For example to read .xml files as string seeds:
///
///   void MyThingNeverCrashes(const std::string& xml) {
///     DoThingsWith(xml);
///   }
///   FUZZ_TEST(MySuite, MyThingNeverCrashes)
///     .WithSeeds(ReadFilesFromDirectory(
///        kCorpusPath,
///        [](std::string_view name) { return absl::EndsWith(name, ".xml"; });
pub unsafe fn ReadFilesFromDirectory_function_fn(
    ret: *mut vector_tuple_string,
    dir: basic_string_view<i8, char_traits_i8>,
    filter: *mut __Cr_function_fn_b280d,
) {
    *ret = vector_tuple_string::new();
    let _out = rt::guard(ret);
    rt::local!(fs_dir, path);
    path::ctor_string_view_void(fs_dir, dir, path::auto_format);
    let _fs_dir = rt::guard(fs_dir);
    {
        {
            rt::temp!(t_1, LogMessageFatal);
            rt::temp!(t_2, basic_string<i8>);
            if !is_directory(fs_dir) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                    89,
                    c"std::filesystem::is_directory(fs_dir)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                    LogMessage::op_shl_i8_array_ref::<18>(
                        LogMessage::op_shl_i8_array_ref::<40>(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                        ),
                        rt::literal(b"Not a directory: \0"),
                    ),
                    {
                        path::string(t_2.p(), fs_dir);
                        t_2.live()
                    },
                ));
            }
        }
    }
    {
        let mut range_1 = rt::room!(recursive_directory_iterator);
        recursive_directory_iterator::ctor(&raw mut range_1, fs_dir, directory_options_::none);
        let _range_1 = rt::guard(&raw mut range_1);
        let mut begin_1 = begin(recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
            &raw const range_1,
        ));
        let _begin_1 = rt::guard(&raw mut begin_1);
        let mut end_1 = end(recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
            &raw const range_1,
        ));
        let _end_1 = rt::guard(&raw mut end_1);
        while op_ne(&raw const begin_1, &raw const end_1) {
            'next: {
                let entry = recursive_directory_iterator::op_deref(&raw const begin_1);
                if is_directory(directory_entry::to_path_ref(entry)) {
                    break 'next;
                }
                if {
                    rt::temp!(t_3, basic_string<i8>);
                    path::string(t_3.p(), directory_entry::path(entry));
                    !__Cr_function_fn_b280d::__Cr_call_T_const_bc355(
                        filter,
                        <basic_string<i8>>::to_string_view(t_3.live()),
                    )
                } {
                    break 'next;
                }
                rt::local!(stream, ifstream);
                ifstream::ctor_path_void(stream, directory_entry::path(entry), ios_base::in_);
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t_4, LogMessageFatal);
                    rt::temp!(t_5, basic_string<i8>);
                    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_4.p(),
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                            97,
                            c"stream.good()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                            LogMessage::op_shl_i8_array_ref::<25>(
                                LogMessage::op_shl_i8_array_ref::<40>(
                                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                                    rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                ),
                                rt::literal(b"Cannot read input file: \0"),
                            ),
                            {
                                path::string(t_5.p(), directory_entry::path(entry));
                                t_5.live()
                            },
                        ));
                    }
                }
                rt::local!(buffer, stringstream);
                stringstream::ctor(buffer);
                let _buffer = rt::guard(buffer);
                ostream::op_shl_streambuf_ptr(
                    (buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    ifstream::rdbuf(stream) as *mut streambuf,
                );
                {
                    rt::temp!(t_6, basic_string<i8>);
                    stringstream::str_(t_6.p(), buffer);
                    vector_tuple_string::__Cr_emplace_back_string_string_ref_1091_eb27e(ret, t_6.live());
                }
            }
            recursive_directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    core::mem::forget(_out);
}

/// Returns parsed dictionary entries from fuzzer dictionary definition in the
/// format specified at https://llvm.org/docs/LibFuzzer.html#dictionaries.
/// If dictionary is in wrong format, return error status.
pub unsafe fn ParseDictionary(ret: *mut StatusOr<vector_string>, text: basic_string_view<i8, char_traits_i8>) {
    let mut parsed_entries = vector_string::new();
    let _parsed_entries = rt::guard(&raw mut parsed_entries);
    let mut line_number: i32 = 0;
    let range_1 = StrSplit_i8(
        ConvertibleToStringView::new_string_view(basic_string_view::<i8, char_traits_i8>::new_T(
            text.data(),
            text.size(),
        )),
        b'\n' as i8,
    );
    let mut begin_1 = Splitter_ByChar_AllowEmpty_string_view::begin(&raw const range_1);
    let end_1 = Splitter_ByChar_AllowEmpty_string_view::end(&raw const range_1);
    while crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::op_ne(
        &raw const begin_1,
        &raw const end_1,
    ) {
        'next: {
            let line = *SplitIterator_77b5::op_deref(&raw const begin_1);
            line_number = line_number.wrapping_add(1);
            if line.empty() || *line.op_index(0) as u8 == b'#' {
                break 'next;
            }
            let first_index = line.find_first_of(b'"' as i8, 0);
            let last_index = line.find_last_of(b'"' as i8, usize::MAX);
            if last_index == usize::MAX {
                {
                    rt::local!(t_3, AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Status);
                    InvalidArgumentError_string_void(
                        t_1.p(),
                        {
                            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                                t_2.p(),
                                {
                                    t_4 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_4
                                },
                                {
                                    AlphaNum::ctor(t_3, line_number);
                                    t_3
                                },
                                {
                                    t_5 = AlphaNum::new(c": missing quotes".as_ptr());
                                    &raw const t_5
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            119,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<vector_string>>::absl_ctor_Status_ref_374_99855(ret, t_1.live());
                }
                return;
            }
            if last_index <= first_index {
                {
                    rt::local!(t_8, AlphaNum);
                    let mut t_9 = rt::room!(AlphaNum);
                    let mut t_10 = rt::room!(AlphaNum);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, Status);
                    InvalidArgumentError_string_void(
                        t_6.p(),
                        {
                            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                                t_7.p(),
                                {
                                    t_9 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_9
                                },
                                {
                                    AlphaNum::ctor(t_8, line_number);
                                    t_8
                                },
                                {
                                    t_10 = AlphaNum::new(c": entry must be enclosed in quotes".as_ptr());
                                    &raw const t_10
                                },
                            );
                            t_7.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            124,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<vector_string>>::absl_ctor_Status_ref_374_99855(ret, t_6.live());
                }
                return;
            }
            // Skip characters outside quotations.
            let entry = line.__Cr_substr_usize_usize_const_620df(
                first_index + 1,
                last_index.wrapping_sub(first_index).wrapping_sub(1),
            );
            rt::local!(parsed_entry, StatusOr<basic_string<i8>>);
            ParseDictionaryEntry(parsed_entry, entry);
            let _parsed_entry = rt::guard(parsed_entry);
            if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(parsed_entry) {
                {
                    rt::local!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    let mut t_14 = rt::room!(AlphaNum);
                    let mut t_15 = rt::room!(AlphaNum);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_16, Status);
                    *t_16.p() = Status::new_string_void(
                        Status::code(<StatusOr<basic_string<i8>>>::status_const(parsed_entry)),
                        {
                            StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
                                t_11.p(),
                                {
                                    t_13 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_13
                                },
                                {
                                    AlphaNum::ctor(t_12, line_number);
                                    t_12
                                },
                                {
                                    t_14 = AlphaNum::new(c": ".as_ptr());
                                    &raw const t_14
                                },
                                {
                                    t_15 = AlphaNum::new_string_view(Status::message(
                                        <StatusOr<basic_string<i8>>>::status_const(parsed_entry),
                                    ));
                                    &raw const t_15
                                },
                            );
                            t_11.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            133,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<vector_string>>::absl_ctor_Status_ref_374_99855(ret, t_16.live());
                }
                return;
            }
            vector_string::__Cr_emplace_back_string_string_ref_1091_fd5af(
                &raw mut parsed_entries,
                OperatorBase::<basic_string<i8>>::internal_statusor_op_deref_a93c3(
                    parsed_entry as *mut OperatorBase<basic_string<i8>>,
                ),
            );
        }
        SplitIterator_77b5::op_inc(&raw mut begin_1);
    }
    <StatusOr<vector_string>>::absl_ctor_T_442_8166d(ret, &raw mut parsed_entries);
}

/// Reads entries from `dictionary_file` and returns a vector usable by
/// .WithDictionary().
///
/// The dictionary file should be in the format specified at
/// https://llvm.org/docs/LibFuzzer.html#dictionaries.
///
/// Example:
///
///   void MyThingNeverCrashes(const std::string& s) {
///     DoThingsWith(s);
///   }
///   FUZZ_TEST(MySuite, MyThingNeverCrashes)
///     .WithDomains(String().WithDictionary(
///       ReadDictionaryFromFile(kDictionaryPath)));
pub unsafe fn ReadDictionaryFromFile(ret: *mut vector_string, dictionary_file: basic_string_view<i8, char_traits_i8>) {
    {
        rt::temp!(t_1, path);
        rt::temp!(t_2, LogMessageFatal);
        path::ctor_string_view_void(t_1.p(), dictionary_file, path::auto_format);
        if is_directory(t_1.live()) {
            ctor_i8_ptr_i32_i8_ptr(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                145,
                c"!std::filesystem::is_directory(dictionary_file)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                LogMessage::op_shl_i8_array_ref::<13>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Not a file: \0"),
                ),
                dictionary_file,
            ));
        }
    }
    rt::local!(fs_path, path);
    path::ctor_string_view_void(fs_path, dictionary_file, path::auto_format);
    let _fs_path = rt::guard(fs_path);
    rt::local!(stream, ifstream);
    ifstream::ctor_path_void(stream, fs_path, ios_base::in_);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_3, LogMessageFatal);
        rt::temp!(t_4, basic_string<i8>);
        if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
            ctor_i8_ptr_i32_i8_ptr(
                t_3.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                149,
                c"stream.good()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                LogMessage::op_shl_i8_array_ref::<32>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Error reading dictionary file: \0"),
                ),
                {
                    path::string(t_4.p(), fs_path);
                    t_4.live()
                },
            ));
        }
    }
    rt::local!(buffer, stringstream);
    stringstream::ctor(buffer);
    let _buffer = rt::guard(buffer);
    ostream::op_shl_streambuf_ptr(
        (buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        ifstream::rdbuf(stream) as *mut streambuf,
    );
    rt::local!(parsed_entries, StatusOr<vector_string>);
    {
        rt::temp!(t_5, basic_string<i8>);
        stringstream::str__const(t_5.p(), buffer);
        ParseDictionary(parsed_entries, <basic_string<i8>>::to_string_view(t_5.live()));
    }
    let _parsed_entries = rt::guard(parsed_entries);
    {
        rt::temp!(t_6, LogMessageFatal);
        rt::temp!(t_7, basic_string<i8>);
        if !Status::ok(<StatusOr<vector_string>>::status_const(parsed_entries)) {
            ctor_i8_ptr_i32_i8_ptr(
                t_6.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                155,
                c"parsed_entries.status().ok()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_i8_array_ref::<3>(
                    op_shl(
                        LogMessage::op_shl_i8_array_ref::<33>(
                            LogMessage::op_shl_i8_array_ref::<40>(
                                LogMessage::InternalStream(t_6.live() as *mut LogMessage),
                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                            ),
                            rt::literal(b"Could not parse dictionary file \0"),
                        ),
                        {
                            path::string(t_7.p(), fs_path);
                            t_7.live()
                        },
                    ),
                    rt::literal(b": \0"),
                ),
                <StatusOr<vector_string>>::status_const(parsed_entries),
            ));
        }
    }
    vector_string::__Cr_ctor_vector_string_ref_80f08(
        ret,
        OperatorBase::<vector_string>::internal_statusor_op_deref_a93c3(
            parsed_entries as *mut OperatorBase<vector_string>,
        ),
    );
}

/// When called during the fixture setup (in the constructor or SetUp()), skips
/// calling property functions until the matching teardown (destructor or
/// TearDown()). When called in a property function, skips adding the current
/// input to the corpus when fuzzing.
///
/// Note that this function should not be called frequently due to engine
/// limitation and efficiency reasons. Consider refining the domain definitions
/// to restrict input generation if possible.
pub unsafe fn SkipTestsOrCurrentInput() { Runtime::SetSkippingRequested(Runtime::instance(), true); }

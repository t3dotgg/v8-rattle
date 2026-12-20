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

use crate::experimental::redline::commands::minimize_command::Call;
use crate::imports::{
    c_unescape, construct_with_file_and_failure_msg, shl, shl_string_view, str_cat, str_cat_with_c,
    str_cat_with_c_and_d,
};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, SplitIterator, Splitter, ne};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_split::str_split;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, directory_entry, directory_options_, end_recursive_directory_iterator,
    is_directory_path, ne_recursive_directory_iterator, path, recursive_directory_iterator,
};
use crate::lib::fstream::basic_ifstream;
use crate::lib::functional::function_14;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_stringstream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorStringTupleAllocatorI8Allocator};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::Runtime;
use rt::offset_of;

pub unsafe fn parse_dictionary_entry(ret: *mut StatusOr<basic_string<i8>>, entry: basic_string_view<i8, CharTraitsI8>) {
    // We can't use absl::c_unescape directly on the string, because it assumes hex
    // codes can have more than 2 digits, which is not the case here. "\x41BC" is
    // a valid entry that should be unescaped to "ABC", but absl::c_unescape will
    // fail as it will interpret it as a 4-digit hex code, which does not fit
    // into a single byte.
    // We unescape "\\", "\"", as well as each 2-digit hex codes (e.g. "\xab").
    rt::object!(basic_string<i8>, parsed_entry = <basic_string<i8>>::construct());
    let mut i: i32 = 0;
    while (i as usize) < entry.size() {
        if *entry.index(i as usize) != 92 {
            // Handle unescaped character
            <basic_string<i8>>::push_back(parsed_entry, *entry.index(i as usize));
            i = i.wrapping_add(1);
        } else if (i.wrapping_add(1) as usize) < entry.size()
            && (*entry.index(i.wrapping_add(1) as usize) == 92
                || *entry.index(i.wrapping_add(1) as usize) as u8 == b'"')
        {
            // Handle \\ and \"
            <basic_string<i8>>::push_back(parsed_entry, *entry.index(i.wrapping_add(1) as usize));
            i = i.wrapping_add(2);
        } else if (i.wrapping_add(3) as usize) < entry.size() && *entry.index(i.wrapping_add(1) as usize) as u8 == b'x'
        {
            // Handle \xHH escape sequence
            rt::object!(basic_string<i8>, unescaped_hex = <basic_string<i8>>::construct());
            rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
            if !c_unescape(entry.substr_i8(i as usize, 4), unescaped_hex, error) {
                {
                    let mut t = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_6, Status);
                    invalid_argument_error(
                        t_6.p(),
                        {
                            str_cat_with_c_and_d(
                                t_2.p(),
                                {
                                    t = AlphaNum::new(c"Could not unescape ".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 4));
                                    &raw const t_3
                                },
                                {
                                    t_4 = AlphaNum::new(c": ".as_ptr());
                                    &raw const t_4
                                },
                                {
                                    t_5 = AlphaNum::from_string(error);
                                    &raw const t_5
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            62,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<basic_string<i8>>>::construct_from_status(ret, t_6.live());
                }
                return;
            }
            if <basic_string<i8>>::size(unescaped_hex) != 1 {
                {
                    let mut t = rt::room!(AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, Status);
                    invalid_argument_error(
                        t_4.p(),
                        {
                            str_cat(
                                t_3.p(),
                                {
                                    t = AlphaNum::new(c"Could not unescape ".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_2 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 4));
                                    &raw const t_2
                                },
                            );
                            t_3.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<basic_string<i8>>>::construct_from_status(ret, t_4.live());
                }
                return;
            }
            <basic_string<i8>>::append(parsed_entry, unescaped_hex);
            i = i.wrapping_add(4);
        } else {
            // No other escape sequences are allowed.
            {
                let mut t = rt::room!(AlphaNum);
                let mut t_2 = rt::room!(AlphaNum);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, Status);
                invalid_argument_error(
                    t_4.p(),
                    {
                        str_cat(
                            t_3.p(),
                            {
                                t = AlphaNum::new(c"Invalid escape sequence in dictionary entry: ".as_ptr());
                                &raw const t
                            },
                            {
                                t_2 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 2));
                                &raw const t_2
                            },
                        );
                        t_3.live()
                    },
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        72,
                        c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                    ),
                );
                <StatusOr<basic_string<i8>>>::construct_from_status(ret, t_4.live());
            }
            return;
        }
    }
    <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(ret, parsed_entry);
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
///     .WithSeeds(read_files_from_directory(kCorpusPath));
///
pub unsafe fn read_files_from_directory(
    ret: *mut VectorStringTupleAllocatorI8Allocator,
    dir: basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::temp!(t, function_14);
        function_14::construct_2::<ReadFilesFromDirectoryClosure>(t.p(), ReadFilesFromDirectoryClosure { _empty: 0 });
        read_files_from_directory_with_filter(ret, dir, t.live());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadFilesFromDirectoryClosure {
    pub _empty: u8,
}

impl ReadFilesFromDirectoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: basic_string_view<i8, CharTraitsI8>) -> bool { true }
}

impl Call<basic_string_view<i8, CharTraitsI8>, bool, 0, (), 0> for ReadFilesFromDirectoryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: basic_string_view<i8, CharTraitsI8>) -> bool {
        ReadFilesFromDirectoryClosure::call(this, p1)
    }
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
///     .WithSeeds(read_files_from_directory(
///        kCorpusPath,
///        [](std::string_view name) { return absl::ends_with(name, ".xml"; });
pub unsafe fn read_files_from_directory_with_filter(
    ret: *mut VectorStringTupleAllocatorI8Allocator,
    dir: basic_string_view<i8, CharTraitsI8>,
    filter: *mut function_14,
) {
    *ret = VectorStringTupleAllocatorI8Allocator::new();
    let _out = rt::guard(ret);
    rt::object!(
        path,
        fs_dir =
            path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(dir)
    );
    {
        {
            rt::temp!(t, LogMessageFatal);
            rt::temp!(t_2, basic_string<i8>);
            if !is_directory_path(fs_dir) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                    89,
                    c"std::filesystem::is_directory(fs_dir)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(shl(
                    LogMessage::shl_i8::<18>(
                        LogMessage::shl_i8::<40>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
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
        let mut range = rt::room!(recursive_directory_iterator);
        recursive_directory_iterator::construct(&raw mut range, fs_dir, directory_options_::NONE);
        let _range = rt::guard(&raw mut range);
        rt::scoped!(
            recursive_directory_iterator,
            begin = begin_recursive_directory_iterator(recursive_directory_iterator::new_copy(&raw const range))
        );
        rt::scoped!(
            recursive_directory_iterator,
            end = end_recursive_directory_iterator(recursive_directory_iterator::new_copy(&raw const range))
        );
        while ne_recursive_directory_iterator(&raw const begin, &raw const end) {
            'next: {
                let entry = recursive_directory_iterator::deref(&raw const begin);
                if is_directory_path(directory_entry::to_path(entry)) {
                    break 'next;
                }
                if {
                    rt::temp!(t, basic_string<i8>);
                    path::string(t.p(), directory_entry::path(entry));
                    !function_14::call_2(filter, <basic_string<i8>>::to_string_view(t.live()))
                } {
                    break 'next;
                }
                rt::object!(stream = basic_ifstream::construct(directory_entry::path(entry), ios_base::IN));
                {
                    rt::temp!(t, LogMessageFatal);
                    rt::temp!(t_2, basic_string<i8>);
                    if !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(stream, -3)) {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                            97,
                            c"stream.good()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(shl(
                            LogMessage::shl_i8::<25>(
                                LogMessage::shl_i8::<40>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                ),
                                rt::literal(b"Cannot read input file: \0"),
                            ),
                            {
                                path::string(t_2.p(), directory_entry::path(entry));
                                t_2.live()
                            },
                        ));
                    }
                }
                rt::object!(buffer = basic_stringstream::construct());
                basic_ostream::shl_streambuf(
                    (buffer as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    basic_ifstream::rdbuf(stream) as *mut basic_streambuf,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    basic_stringstream::str_mut(t.p(), buffer);
                    VectorStringTupleAllocatorI8Allocator::emplace_back_string_basic_string(ret, t.live());
                }
            }
            recursive_directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_out);
}

/// Returns parsed dictionary entries from fuzzer dictionary definition in the
/// format specified at https://llvm.org/docs/LibFuzzer.html#dictionaries.
/// If dictionary is in wrong format, return error status.
pub unsafe fn parse_dictionary(ret: *mut StatusOr<VectorStringAllocator>, text: basic_string_view<i8, CharTraitsI8>) {
    rt::scoped!(VectorStringAllocator, parsed_entries = VectorStringAllocator::new());
    let mut line_number: i32 = 0;
    let range = str_split(
        ConvertibleToStringView::from_string_view(basic_string_view::<i8, CharTraitsI8>::with_s(
            text.data(),
            text.size(),
        )),
        b'\n' as i8,
    );
    let mut begin = Splitter::begin(&raw const range);
    let end = Splitter::end(&raw const range);
    while ne(&raw const begin, &raw const end) {
        'next: {
            let line = *SplitIterator::deref(&raw const begin);
            line_number = line_number.wrapping_add(1);
            if line.empty() || *line.index(0) as u8 == b'#' {
                break 'next;
            }
            let first_index = line.find_first_of(b'"' as i8, 0);
            let last_index = line.find_last_of(b'"' as i8, usize::MAX);
            if last_index == usize::MAX {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_5, Status);
                    invalid_argument_error(
                        t_5.p(),
                        {
                            str_cat_with_c(
                                t_2.p(),
                                {
                                    t_3 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    AlphaNum::construct(t, line_number);
                                    t
                                },
                                {
                                    t_4 = AlphaNum::new(c": missing quotes".as_ptr());
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            119,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t_5.live());
                }
                return;
            }
            if last_index <= first_index {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, Status);
                    invalid_argument_error(
                        t_5.p(),
                        {
                            str_cat_with_c(
                                t_4.p(),
                                {
                                    t_2 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_2
                                },
                                {
                                    AlphaNum::construct(t, line_number);
                                    t
                                },
                                {
                                    t_3 = AlphaNum::new(c": entry must be enclosed in quotes".as_ptr());
                                    &raw const t_3
                                },
                            );
                            t_4.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            124,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t_5.live());
                }
                return;
            }
            // Skip characters outside quotations.
            let entry = line.substr_i8(first_index + 1, last_index.wrapping_sub(first_index).wrapping_sub(1));
            rt::object!(StatusOr<basic_string<i8>>, parsed_entry = parse_dictionary_entry(entry));
            if !<StatusOr<basic_string<i8>>>::ok(parsed_entry) {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, Status);
                    *t_6.p() = Status::with_code_and_msg_string(
                        Status::code(<StatusOr<basic_string<i8>>>::status(parsed_entry)),
                        {
                            str_cat_with_c_and_d(
                                t_5.p(),
                                {
                                    t_2 = AlphaNum::new(c"Unparseable dictionary entry at line ".as_ptr());
                                    &raw const t_2
                                },
                                {
                                    AlphaNum::construct(t, line_number);
                                    t
                                },
                                {
                                    t_3 = AlphaNum::new(c": ".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = AlphaNum::from_string_view(Status::message(
                                        <StatusOr<basic_string<i8>>>::status(parsed_entry),
                                    ));
                                    &raw const t_4
                                },
                            );
                            t_5.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            133,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        ),
                    );
                    <StatusOr<VectorStringAllocator>>::construct_from_status(ret, t_6.live());
                }
                return;
            }
            VectorStringAllocator::emplace_back_string::<*mut basic_string<i8>>(
                &raw mut parsed_entries,
                OperatorBase::<basic_string<i8>>::deref_mut(parsed_entry as *mut OperatorBase<basic_string<i8>>),
            );
        }
        SplitIterator::inc(&raw mut begin);
    }
    <StatusOr<VectorStringAllocator>>::construct_from_u(ret, &raw mut parsed_entries);
}

/// Reads entries from `dictionary_file` and returns a vector usable by
/// .with_dictionary().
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
///     .with_domains(String().with_dictionary(
///       read_dictionary_from_file(kDictionaryPath)));
pub unsafe fn read_dictionary_from_file(
    ret: *mut VectorStringAllocator,
    dictionary_file: basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::temp!(t, path);
        rt::temp!(t_2, LogMessageFatal);
        path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            t.p(),
            dictionary_file,
        );
        if !!is_directory_path(t.live()) {
            construct_with_file_and_failure_msg(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                145,
                c"!std::filesystem::is_directory(dictionary_file)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(shl_string_view(
                LogMessage::shl_i8::<13>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t_2.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Not a file: \0"),
                ),
                dictionary_file,
            ));
        }
    }
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            dictionary_file
        )
    );
    rt::object!(stream = basic_ifstream::construct(fs_path, ios_base::IN));
    {
        rt::temp!(t, LogMessageFatal);
        rt::temp!(t_2, basic_string<i8>);
        if !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(stream, -3)) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                149,
                c"stream.good()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(shl(
                LogMessage::shl_i8::<32>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"Error reading dictionary file: \0"),
                ),
                {
                    path::string(t_2.p(), fs_path);
                    t_2.live()
                },
            ));
        }
    }
    rt::object!(buffer = basic_stringstream::construct());
    basic_ostream::shl_streambuf(
        (buffer as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        basic_ifstream::rdbuf(stream) as *mut basic_streambuf,
    );
    rt::local!(parsed_entries, StatusOr<VectorStringAllocator>);
    {
        rt::temp!(t, basic_string<i8>);
        basic_stringstream::str(t.p(), buffer);
        parse_dictionary(parsed_entries, <basic_string<i8>>::to_string_view(t.live()));
    }
    let _parsed_entries = rt::guard(parsed_entries);
    {
        rt::temp!(t, LogMessageFatal);
        rt::temp!(t_2, basic_string<i8>);
        if !Status::ok(<StatusOr<VectorStringAllocator>>::status(parsed_entries)) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                155,
                c"parsed_entries.status().ok()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_v_2::<*const Status>(
                LogMessage::shl_i8::<3>(
                    shl(
                        LogMessage::shl_i8::<33>(
                            LogMessage::shl_i8::<40>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                            ),
                            rt::literal(b"Could not parse dictionary file \0"),
                        ),
                        {
                            path::string(t_2.p(), fs_path);
                            t_2.live()
                        },
                    ),
                    rt::literal(b": \0"),
                ),
                <StatusOr<VectorStringAllocator>>::status(parsed_entries),
            ));
        }
    }
    VectorStringAllocator::construct_copy_string(
        ret,
        OperatorBase::<VectorStringAllocator>::deref_mut(parsed_entries as *mut OperatorBase<VectorStringAllocator>),
    );
}

/// When called during the fixture setup (in the constructor or set_up()), skips
/// calling property functions until the matching teardown (destructor or
/// tear_down()). When called in a property function, skips adding the current
/// input to the corpus when fuzzing.
///
/// Note that this function should not be called frequently due to engine
/// limitation and efficiency reasons. Consider refining the domain definitions
/// to restrict input generation if possible.
pub unsafe fn skip_tests_or_current_input() { Runtime::set_skipping_requested(Runtime::instance(), true); }

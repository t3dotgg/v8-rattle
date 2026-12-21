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

use crate::imports::{
    c_unescape, construct_with_file_and_failure_msg, shl, shl_string_view, str_cat, str_cat_with_alpha_num,
    str_cat_with_alpha_num_and_alpha_num,
};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_split_internal::{ConvertibleToStringView, ne};
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_split::str_split;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, directory_options_, end_recursive_directory_iterator, is_directory_path,
    ne_recursive_directory_iterator, path, recursive_directory_iterator,
};
use crate::lib::fstream::ifstream;
use crate::lib::functional::function_2;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::tuple::TupleStringBasicStringI8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::Runtime;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn parse_dictionary_entry(ret: Ptr<StatusOr<string>>, entry: string_view) {
    // We can't use absl::c_unescape directly on the string, because it assumes hex
    // codes can have more than 2 digits, which is not the case here. "\x41BC" is
    // a valid entry that should be unescaped to "ABC", but absl::c_unescape will
    // fail as it will interpret it as a 4-digit hex code, which does not fit
    // into a single byte.
    // We unescape "\\", "\"", as well as each 2-digit hex codes (e.g. "\xab").
    rt::scoped!(string, parsed_entry = string::new());
    let mut i: i32 = 0;
    while (i as usize) < entry.size() {
        if *entry.index(i as usize) != 92 {
            // Handle unescaped character
            parsed_entry.push_back(*entry.index(i as usize));
            i = i.wrapping_add(1);
        } else if (i.wrapping_add(1) as usize) < entry.size()
            && (*entry.index(i.wrapping_add(1) as usize) == 92
                || *entry.index(i.wrapping_add(1) as usize) as u8 == b'"')
        {
            // Handle \\ and \"
            parsed_entry.push_back(*entry.index(i.wrapping_add(1) as usize));
            i = i.wrapping_add(2);
        } else if (i.wrapping_add(3) as usize) < entry.size() && *entry.index(i.wrapping_add(1) as usize) as u8 == b'x'
        {
            // Handle \xHH escape sequence
            rt::scoped!(string, unescaped_hex = string::new());
            rt::scoped!(string, error = string::new());
            if !c_unescape(rt::same_bytes(entry.substr_i8(i as usize, 4)), unescaped_hex.p().raw(), error.p().raw()) {
                {
                    let mut t = AlphaNum::new(c"Could not unescape ".p());
                    let mut t_3 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 4));
                    let mut t_4 = AlphaNum::new(c": ".p());
                    let mut t_5 = AlphaNum::from_string(error.p());
                    rt::temp!(t_2, string);
                    str_cat_with_alpha_num_and_alpha_num(
                        t_2.p().raw(),
                        t.p().raw(),
                        t_3.p().raw(),
                        t_4.p().raw(),
                        t_5.p().raw(),
                    );
                    rt::object!(
                        Status,
                        t_6 = invalid_argument_error(
                            t_2.live(),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                62,
                                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t_6);
                }
                return;
            }
            if unescaped_hex.size() != 1 {
                {
                    let mut t = AlphaNum::new(c"Could not unescape ".p());
                    let mut t_2 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 4));
                    rt::temp!(t_3, string);
                    str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
                    rt::object!(
                        Status,
                        t_4 = invalid_argument_error(
                            t_3.live(),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                66,
                                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t_4);
                }
                return;
            }
            parsed_entry.append(unescaped_hex.p());
            i = i.wrapping_add(4);
        } else {
            // No other escape sequences are allowed.
            {
                let mut t = AlphaNum::new(c"Invalid escape sequence in dictionary entry: ".p());
                let mut t_2 = AlphaNum::from_string_view(entry.substr_i8(i as usize, 2));
                rt::temp!(t_3, string);
                str_cat(t_3.p().raw(), t.p().raw(), t_2.p().raw());
                rt::object!(
                    Status,
                    t_4 = invalid_argument_error(
                        t_3.live(),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            72,
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t_4);
            }
            return;
        }
    }
    ret.construct_from_value(parsed_entry.p());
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
pub unsafe fn read_files_from_directory(
    ret: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>,
    dir: string_view,
) {
    read_files_from_directory_with_filter(
        ret,
        dir,
        Ptr::to(
            &mut rt::scoped::<function_2<*mut string_view>>(rt::function!(|_: *mut string_view| -> bool { true })).0,
        ),
    );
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
    ret: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>,
    dir: string_view,
    filter: Ptr<function_2<*mut string_view>>,
) {
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    rt::object!(path, fs_dir = path::construct::<string_view, string_view>(dir));
    {
        if !is_directory_path(fs_dir) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                89,
                c"std::filesystem::is_directory(fs_dir)".as_ptr(),
            );
            let a = t
                .live()
                .internal_stream()
                .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                .shl_i8::<18>(Ptr::new(rt::literal(b"Not a directory: \0")))
                .raw();
            rt::object!(string, t_2 = fs_dir.string());
            rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
        }
    }
    {
        let mut range = rt::room!(recursive_directory_iterator);
        range.construct(fs_dir, directory_options_::NONE);
        let _range = rt::guard(range.p());
        rt::scoped!(
            recursive_directory_iterator,
            begin = begin_recursive_directory_iterator(recursive_directory_iterator::new_copy(range.p()))
        );
        rt::scoped!(
            recursive_directory_iterator,
            end = end_recursive_directory_iterator(recursive_directory_iterator::new_copy(range.p()))
        );
        while ne_recursive_directory_iterator(begin.p(), end.p()) {
            'next: {
                let entry = begin.deref();
                if is_directory_path(entry.to_path()) {
                    break 'next;
                }
                if {
                    rt::object!(string, t = entry.path().string());
                    !filter.call(t.to_basic_string_view())
                } {
                    break 'next;
                }
                rt::object!(stream = ifstream::construct(entry.path(), ios_base::IN));
                if !rt::virtual_base::<ifstream, ios>(stream, -3).good() {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                        97,
                        c"stream.good()".as_ptr(),
                    );
                    let a = t
                        .live()
                        .internal_stream()
                        .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                        .shl_i8::<25>(Ptr::new(rt::literal(b"Cannot read input file: \0")))
                        .raw();
                    rt::object!(string, t_2 = entry.path().string());
                    rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
                }
                rt::object!(buffer = stringstream::construct());
                buffer
                    .cast::<u8>()
                    .add(offset_of!(stringstream, vptr_16))
                    .cast::<ostream>()
                    .shl_streambuf(stream.rdbuf().cast());
                rt::object!(string, t = buffer.str_move());
                ret.emplace_back_with_arg::<string, _>(t);
            }
            begin.inc();
        }
    }
    core::mem::forget(_out);
}

/// Returns parsed dictionary entries from fuzzer dictionary definition in the
/// format specified at https://llvm.org/docs/LibFuzzer.html#dictionaries.
/// If dictionary is in wrong format, return error status.
pub unsafe fn parse_dictionary(ret: Ptr<StatusOr<vector<string, allocator<string>>>>, text: string_view) {
    rt::scoped!(vector<string, allocator<string>>, parsed_entries = vector::<string, allocator<string>>::new());
    let mut line_number: i32 = 0;
    let range = str_split(
        ConvertibleToStringView::from_string_view(string_view::with_value(text.data(), text.size())),
        b'\n' as i8,
    );
    let begin = range.begin();
    let end = range.end();
    while ne(begin.p(), end.p()) {
        'next: {
            let line = *begin.deref();
            line_number = line_number.wrapping_add(1);
            if line.empty() || *line.index(0) as u8 == b'#' {
                break 'next;
            }
            let first_index = line.find_first_of(b'"' as i8, 0);
            let last_index = line.find_last_of(b'"' as i8, usize::MAX);
            if last_index == usize::MAX {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_3 = AlphaNum::new(c"Unparseable dictionary entry at line ".p());
                    t.construct(line_number);
                    let mut t_4 = AlphaNum::new(c": missing quotes".p());
                    rt::temp!(t_2, string);
                    str_cat_with_alpha_num(t_2.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw());
                    rt::object!(
                        Status,
                        t_5 = invalid_argument_error(
                            t_2.live(),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                119,
                                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t_5);
                }
                return;
            }
            if last_index <= first_index {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = AlphaNum::new(c"Unparseable dictionary entry at line ".p());
                    t.construct(line_number);
                    let mut t_3 = AlphaNum::new(c": entry must be enclosed in quotes".p());
                    rt::temp!(t_4, string);
                    str_cat_with_alpha_num(t_4.p().raw(), t_2.p().raw(), t.raw(), t_3.p().raw());
                    rt::object!(
                        Status,
                        t_5 = invalid_argument_error(
                            t_4.live(),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                124,
                                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t_5);
                }
                return;
            }
            // Skip characters outside quotations.
            let entry = line.substr_i8(first_index + 1, last_index.wrapping_sub(first_index).wrapping_sub(1));
            rt::object!(StatusOr<string>, parsed_entry = parse_dictionary_entry(entry));
            if !parsed_entry.ok() {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    rt::temp!(t_5, string);
                    rt::scoped!(
                        Status,
                        t_6 = Status::with_code_and_msg_string(
                            parsed_entry.status().code(),
                            {
                                t_2 = AlphaNum::new(c"Unparseable dictionary entry at line ".p());
                                t.construct(line_number);
                                t_3 = AlphaNum::new(c": ".p());
                                t_4 = AlphaNum::from_string_view(parsed_entry.status().message());
                                str_cat_with_alpha_num_and_alpha_num(
                                    t_5.p().raw(),
                                    t_2.p().raw(),
                                    t.raw(),
                                    t_3.p().raw(),
                                    t_4.p().raw(),
                                );
                                t_5.live()
                            },
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                133,
                                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t_6.p());
                }
                return;
            }
            parsed_entries
                .emplace_back_with_arg::<string, _>((*parsed_entry.cast::<OperatorBase<string>>()).deref_mut());
        }
        begin.inc();
    }
    ret.construct_from_value(parsed_entries.p());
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
///     .with_domains(String().WithDictionary(
///       read_dictionary_from_file(kDictionaryPath)));
pub unsafe fn read_dictionary_from_file(ret: Ptr<vector<string, allocator<string>>>, dictionary_file: string_view) {
    {
        rt::temp!(t, path);
        t.p().construct(dictionary_file);
        if !!is_directory_path(t.live()) {
            rt::temp!(t_2, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t_2.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                145,
                c"!std::filesystem::is_directory(dictionary_file)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                t_2.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<13>(Ptr::new(rt::literal(b"Not a file: \0")))
                    .raw(),
                rt::same_bytes(dictionary_file),
            )));
        }
    }
    rt::object!(path, fs_path = path::construct::<string_view, string_view>(dictionary_file));
    rt::object!(stream = ifstream::construct(fs_path, ios_base::IN));
    if !rt::virtual_base::<ifstream, ios>(stream, -3).good() {
        rt::temp!(t, LogMessageFatal);
        construct_with_file_and_failure_msg(
            t.p().raw(),
            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
            149,
            c"stream.good()".as_ptr(),
        );
        let a = t
            .live()
            .internal_stream()
            .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
            .shl_i8::<32>(Ptr::new(rt::literal(b"Error reading dictionary file: \0")))
            .raw();
        rt::object!(string, t_2 = fs_path.string());
        rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
    }
    rt::object!(buffer = stringstream::construct());
    buffer.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_streambuf(stream.rdbuf().cast());
    rt::local!(parsed_entries, StatusOr<vector<string, allocator<string>>>);
    {
        rt::object!(string, t = buffer.str());
        parse_dictionary(parsed_entries, t.to_basic_string_view());
    }
    let _parsed_entries = rt::guard(parsed_entries);
    if !parsed_entries.status().ok() {
        rt::temp!(t, LogMessageFatal);
        construct_with_file_and_failure_msg(
            t.p().raw(),
            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
            155,
            c"parsed_entries.status().ok()".as_ptr(),
        );
        let a = t
            .live()
            .internal_stream()
            .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
            .shl_i8::<33>(Ptr::new(rt::literal(b"Could not parse dictionary file \0")))
            .raw();
        rt::object!(string, t_2 = fs_path.string());
        rt::zeroed!(Voidify)
            .and((*shl(a, t_2.raw())).shl_i8::<3>(Ptr::new(rt::literal(b": \0"))).shl_value_3(parsed_entries.status()));
    }
    *ret.m() = vector::new_copy_vector(
        (*parsed_entries.cast::<OperatorBase<vector<string, allocator<string>>>>()).deref_mut(),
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
pub unsafe fn skip_tests_or_current_input() { Runtime::instance().set_skipping_requested(true); }

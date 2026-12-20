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
    CUnescape, StrCat, StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref,
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum, ctor_i8_ptr_i32_i8_ptr, op_shl, op_shl_string_view,
};
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_options::directory_options_;
use crate::lib::__filesystem::operations::is_directory;
use crate::lib::__filesystem::path::path;
use crate::lib::__filesystem::recursive_directory_iterator::{begin, end, op_ne, recursive_directory_iterator};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::{
    ConvertibleToStringView, SplitIterator_77b5, Splitter_ByChar_AllowEmpty_string_view,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::StrSplit_i8;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::__functional::function::__Cr_function_fn_b280d;
use crate::test_::unittests::copies::lib::__vector::vector::vector_tuple_string;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase_string, OperatorBase_vector_string,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::InvalidArgumentError_string_void;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_string, StatusOr_vector_string,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::Runtime;

pub unsafe fn ParseDictionaryEntry(ret: *mut StatusOr_string, entry: string_view) {
    // We can't use absl::CUnescape directly on the string, because it assumes hex
    // codes can have more than 2 digits, which is not the case here. "\x41BC" is
    // a valid entry that should be unescaped to "ABC", but absl::CUnescape will
    // fail as it will interpret it as a 4-digit hex code, which does not fit
    // into a single byte.
    // We unescape "\\", "\"", as well as each 2-digit hex codes (e.g. "\xab").
    let mut parsed_entry = rt::room!(string);
    string::ctor(&raw mut parsed_entry);
    let _parsed_entry = rt::guard(&raw mut parsed_entry);
    let mut i: i32 = 0;
    while (i as usize) < entry.__Cr_size_const_ed89c() {
        if *entry.__Cr_op_index_usize_const_fff00(i as usize) != 92 {
            string::push_back(&raw mut parsed_entry, *entry.__Cr_op_index_usize_const_fff00(i as usize));
            i = i.wrapping_add(1);
        } else if (i.wrapping_add(1) as usize) < entry.__Cr_size_const_ed89c()
            && (*entry.__Cr_op_index_usize_const_fff00(i.wrapping_add(1) as usize) == 92
                || *entry.__Cr_op_index_usize_const_fff00(i.wrapping_add(1) as usize) as u8 == b'"')
        {
            string::push_back(
                &raw mut parsed_entry,
                *entry.__Cr_op_index_usize_const_fff00(i.wrapping_add(1) as usize),
            );
            i = i.wrapping_add(2);
        } else if (i.wrapping_add(3) as usize) < entry.__Cr_size_const_ed89c()
            && *entry.__Cr_op_index_usize_const_fff00(i.wrapping_add(1) as usize) as u8 == b'x'
        {
            let mut unescaped_hex = rt::room!(string);
            string::ctor(&raw mut unescaped_hex);
            let _unescaped_hex = rt::guard(&raw mut unescaped_hex);
            let mut error = rt::room!(string);
            string::ctor(&raw mut error);
            let _error = rt::guard(&raw mut error);
            if !CUnescape(
                entry.__Cr_substr_usize_usize_const_620df(i as usize, 4),
                &raw mut unescaped_hex,
                &raw mut error,
            ) {
                {
                    let mut t_3 = rt::room!(AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    let mut t_6 = rt::room!(AlphaNum);
                    rt::temp!(t_2, string);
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
                                    t_6 = AlphaNum::new_allocator_i8(&raw const error);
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
                    StatusOr_string::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            if string::size(&raw const unescaped_hex) != 1 {
                {
                    let mut t_9 = rt::room!(AlphaNum);
                    let mut t_10 = rt::room!(AlphaNum);
                    rt::temp!(t_8, string);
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
                    StatusOr_string::ctor_Status_0(ret, t_7.live());
                }
                return;
            }
            string::append_string_ref(&raw mut parsed_entry, &raw const unescaped_hex);
            i = i.wrapping_add(4);
        } else {
            {
                let mut t_13 = rt::room!(AlphaNum);
                let mut t_14 = rt::room!(AlphaNum);
                rt::temp!(t_12, string);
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
                StatusOr_string::ctor_Status_0(ret, t_11.live());
            }
            return;
        }
    }
    StatusOr_string::ctor_string_0(ret, &raw mut parsed_entry);
}

pub unsafe fn ReadFilesFromDirectory(ret: *mut vector_tuple_string, dir: string_view) {
    {
        rt::large_temp!(t_1, __Cr_function_fn_b280d);
        __Cr_function_fn_b280d::ctor_Lambda_void(t_1.p(), ReadFilesFromDirectory_Lambda { _empty: 0 });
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
    pub unsafe fn call(this: *const Self, p1: string_view) -> bool { true }
}

pub unsafe fn ReadFilesFromDirectory_function_fn(
    ret: *mut vector_tuple_string,
    dir: string_view,
    filter: *mut __Cr_function_fn_b280d,
) {
    *ret = vector_tuple_string::new();
    let _out = rt::guard(ret);
    let mut fs_dir = rt::room!(path);
    path::ctor_string_view_void(&raw mut fs_dir, &raw const dir, path::auto_format);
    let _fs_dir = rt::guard(&raw mut fs_dir);
    {
        rt::temp!(t_1, LogMessageFatal);
        rt::temp!(t_2, string);
        if !is_directory(&raw const fs_dir) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                89,
                c"std::filesystem::is_directory(fs_dir)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                LogMessage::op_shl_18(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Not a directory: ".as_ptr() as *const [i8; 18],
                ),
                {
                    path::string(t_2.p(), &raw const fs_dir);
                    t_2.live()
                },
            ));
        }
    }
    {
        let mut range_1 = rt::room!(recursive_directory_iterator);
        recursive_directory_iterator::ctor(&raw mut range_1, &raw const fs_dir, directory_options_::none);
        let ___range1 = rt::guard(&raw mut range_1);
        let mut begin_1 = begin(recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
            &raw const range_1,
        ));
        let ___begin1 = rt::guard(&raw mut begin_1);
        let mut end_1 = end(recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(
            &raw const range_1,
        ));
        let ___end1 = rt::guard(&raw mut end_1);
        while op_ne(&raw const begin_1, &raw const end_1) {
            'next: {
                let entry: *const directory_entry = recursive_directory_iterator::op_deref(&raw const begin_1);
                if is_directory(directory_entry::to_path_ref(entry)) {
                    break 'next;
                }
                if {
                    rt::temp!(t_3, string);
                    path::string(t_3.p(), directory_entry::path(entry));
                    !__Cr_function_fn_b280d::call(filter, string::to_string_view(t_3.live()))
                } {
                    break 'next;
                }
                rt::large!(stream, ifstream);
                ifstream::ctor_path_void(stream, directory_entry::path(entry), ios_base::in_);
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t_4, LogMessageFatal);
                    rt::temp!(t_5, string);
                    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_4.p(),
                            c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                            97,
                            c"stream.good()".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                            LogMessage::op_shl_25(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"Cannot read input file: ".as_ptr() as *const [i8; 25],
                            ),
                            {
                                path::string(t_5.p(), directory_entry::path(entry));
                                t_5.live()
                            },
                        ));
                    }
                }
                rt::large!(buffer, stringstream);
                stringstream::ctor(buffer);
                let _buffer = rt::guard(buffer);
                ostream::op_shl_streambuf_ptr(
                    (buffer as *mut u8).add(16) as *mut ostream,
                    ifstream::rdbuf(stream) as *mut streambuf,
                );
                {
                    rt::temp!(t_6, string);
                    stringstream::str_(t_6.p(), buffer);
                    vector_tuple_string::emplace_back_string(ret, t_6.live())
                };
            }
            recursive_directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    _out.forget();
}

pub unsafe fn ParseDictionary(ret: *mut StatusOr_vector_string, text: string_view) {
    let mut parsed_entries = vector_string::__Cr_new_5aa64();
    let _parsed_entries = rt::guard(&raw mut parsed_entries);
    let mut line_number: i32 = 0;
    let range_1 = StrSplit_i8(
        ConvertibleToStringView::new_string_view(string_view::new_i8_ptr_usize(
            text.__Cr_data_const_6cc5d(),
            text.__Cr_size_const_ed89c(),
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
            if line.__Cr_empty_const_13357() || *line.__Cr_op_index_usize_const_fff00(0) as u8 == b'#' {
                break 'next;
            }
            let first_index: usize = line.find_first_of(b'"' as i8, 0);
            let last_index: usize = line.find_last_of(b'"' as i8, usize::MAX);
            if last_index == usize::MAX {
                {
                    rt::large!(t_3, AlphaNum);
                    let mut t_4 = rt::room!(AlphaNum);
                    let mut t_5 = rt::room!(AlphaNum);
                    rt::temp!(t_2, string);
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
                    StatusOr_vector_string::ctor_Status_0(ret, t_1.live());
                }
                return;
            }
            if last_index <= first_index {
                {
                    rt::large!(t_8, AlphaNum);
                    let mut t_9 = rt::room!(AlphaNum);
                    let mut t_10 = rt::room!(AlphaNum);
                    rt::temp!(t_7, string);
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
                    StatusOr_vector_string::ctor_Status_0(ret, t_6.live());
                }
                return;
            }
            // Skip characters outside quotations.
            let entry: string_view = line.__Cr_substr_usize_usize_const_620df(
                first_index.wrapping_add(1),
                last_index.wrapping_sub(first_index).wrapping_sub(1),
            );
            let mut parsed_entry = rt::room!(StatusOr_string);
            ParseDictionaryEntry(&raw mut parsed_entry, entry);
            let _parsed_entry = rt::guard(&raw mut parsed_entry);
            if !StatusOr_string::ok(&raw const parsed_entry) {
                {
                    rt::large!(t_12, AlphaNum);
                    let mut t_13 = rt::room!(AlphaNum);
                    let mut t_14 = rt::room!(AlphaNum);
                    let mut t_15 = rt::room!(AlphaNum);
                    rt::temp!(t_11, string);
                    rt::temp!(t_16, Status);
                    *t_16.p() = Status::new_string_void(
                        Status::code(StatusOr_string::status_const(&raw const parsed_entry)),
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
                                    t_15 = AlphaNum::new_string_view(Status::message(StatusOr_string::status_const(
                                        &raw const parsed_entry,
                                    )));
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
                    StatusOr_vector_string::ctor_Status_0(ret, t_16.live());
                }
                return;
            }
            vector_string::__Cr_emplace_back_string_string_ref_1084_fd5af(
                &raw mut parsed_entries,
                OperatorBase_string::internal_statusor_op_deref_5b75a(
                    &raw mut parsed_entry as *mut OperatorBase_string,
                ),
            );
        }
        SplitIterator_77b5::op_inc(&raw mut begin_1);
    }
    StatusOr_vector_string::ctor_vector_string_0(ret, &raw mut parsed_entries);
}

pub unsafe fn ReadDictionaryFromFile(ret: *mut vector_string, dictionary_file: string_view) {
    {
        rt::temp!(t_1, path);
        rt::temp!(t_2, LogMessageFatal);
        path::ctor_string_view_void(t_1.p(), &raw const dictionary_file, path::auto_format);
        if is_directory(t_1.live()) {
            ctor_i8_ptr_i32_i8_ptr(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                145,
                c"!std::filesystem::is_directory(dictionary_file)".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                LogMessage::op_shl_13(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Not a file: ".as_ptr() as *const [i8; 13],
                ),
                dictionary_file,
            ));
        }
    }
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(&raw mut fs_path, &raw const dictionary_file, path::auto_format);
    let _fs_path = rt::guard(&raw mut fs_path);
    rt::large!(stream, ifstream);
    ifstream::ctor_path_void(stream, &raw const fs_path, ios_base::in_);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_3, LogMessageFatal);
        rt::temp!(t_4, string);
        if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
            ctor_i8_ptr_i32_i8_ptr(
                t_3.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                149,
                c"stream.good()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                LogMessage::op_shl_32(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"Error reading dictionary file: ".as_ptr() as *const [i8; 32],
                ),
                {
                    path::string(t_4.p(), &raw const fs_path);
                    t_4.live()
                },
            ));
        }
    }
    rt::large!(buffer, stringstream);
    stringstream::ctor(buffer);
    let _buffer = rt::guard(buffer);
    ostream::op_shl_streambuf_ptr(
        (buffer as *mut u8).add(16) as *mut ostream,
        ifstream::rdbuf(stream) as *mut streambuf,
    );
    let mut parsed_entries = rt::room!(StatusOr_vector_string);
    {
        rt::temp!(t_5, string);
        stringstream::str__const(t_5.p(), buffer);
        ParseDictionary(&raw mut parsed_entries, string::to_string_view(t_5.live()));
    }
    let _parsed_entries = rt::guard(&raw mut parsed_entries);
    {
        rt::temp!(t_6, LogMessageFatal);
        rt::temp!(t_7, string);
        if !Status::ok(StatusOr_vector_string::status_const(&raw const parsed_entries)) {
            ctor_i8_ptr_i32_i8_ptr(
                t_6.p(),
                c"../../third_party/fuzztest/src/fuzztest/fuzztest_macros.cc".as_ptr(),
                155,
                c"parsed_entries.status().ok()".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_3(
                    op_shl(
                        LogMessage::op_shl_33(
                            LogMessage::op_shl_40(
                                LogMessage::InternalStream(t_6.live() as *mut LogMessage),
                                c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                            ),
                            c"Could not parse dictionary file ".as_ptr() as *const [i8; 33],
                        ),
                        {
                            path::string(t_7.p(), &raw const fs_path);
                            t_7.live()
                        },
                    ),
                    c": ".as_ptr() as *const [i8; 3],
                ),
                StatusOr_vector_string::status_const(&raw const parsed_entries),
            ));
        }
    }
    vector_string::__Cr_ctor_vector_string_ref_80f08(
        ret,
        OperatorBase_vector_string::internal_statusor_op_deref_bdce4(
            &raw mut parsed_entries as *mut OperatorBase_vector_string,
        ),
    );
}

pub unsafe fn SkipTestsOrCurrentInput() { Runtime::SetSkippingRequested(Runtime::instance(), true); }

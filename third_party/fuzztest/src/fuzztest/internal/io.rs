// Copyright 2022 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/io.cc, third_party/fuzztest/src/fuzztest/internal/io.h

use crate::imports::{Now, __errno_location, ctor_i8_ptr_i32_i8_ptr, op_shl, op_shl_string_view, stderr, strerror};
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_iterator::{begin, directory_iterator, end, op_ne};
use crate::lib::__filesystem::directory_options::directory_options_;
use crate::lib::__filesystem::operations::{create_directories, is_directory};
use crate::lib::__filesystem::path::path;
use crate::lib::__filesystem::recursive_directory_iterator::recursive_directory_iterator;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_i32, optional_string};
use crate::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::sstream::stringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, op_gt_Duration, op_sub};
use crate::src::copies::third_party::abseil_cpp::absl::hash::internal::hash::{HashImpl_string_view, Hash_string_view};
use crate::test_::unittests::copies::lib::__vector::vector::{vector_FilePathAndData, vector_tuple_string};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_e1379;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_655355_c9f9, FormatSpecTemplate_524292, FormatSpecTemplate_524292_524292,
    FormatSpecTemplate_655355_524292, FormatSpecTemplate_655355_524292_524292, FormatSpecTemplate_655355_655355,
    FormatSpecTemplate_655355_655355_524292,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF_i32_i32, FPrintF_i32_i32_string, FPrintF_i32_string, FPrintF_i32_string_string_view,
    FPrintF_i8_array_i32_39d4, FPrintF_string, FPrintF_string_string_view, StrAppendFormat_usize,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::{Span_const_string, Span_const_u8};
use crate::test_::unittests::copies::lib::tuple::{make_tuple_string_ref, tuple_string};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::common::blob_file::{BlobFileReader_vtable, DefaultBlobFileReaderFactory};
use crate::third_party::fuzztest::src::common::defs::AsStringView;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFileGetContents;
use crate::third_party::fuzztest::src::common::remote_file_oss::{RemotePathExists, RemotePathIsDirectory};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::GetStderr;

pub unsafe fn WriteFile(path: string_view, contents: string_view) -> bool {
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    // Just in case the directory does not currently exist.
    // If it does, this is a noop.
    {
        rt::temp!(t_2, path);
        rt::temp!(t_1, string);
        path::string(t_1.p(), {
            path::parent_path(t_2.p(), &raw const fs_path);
            t_2.live()
        });
        CreateDirectory(string::to_string_view(t_1.live()))
    };
    rt::large!(file, ofstream);
    ofstream::ctor_path_void(file, &raw const fs_path, ios_base::out);
    let _file = rt::guard(file);
    op_shl_i8_char_traits_i8(file as *mut ostream, contents);
    ofstream::close(file);
    if !ios::good(rt::virtual_base_const::<ofstream, ios>(file, -3)) {
        FPrintF_i8_array_i32_39d4(
            GetStderr(),
            &FormatSpecTemplate_262148_655355_c9f9::new(c"[!] %s:%d: Error writing %s: (%d) %s\n".as_ptr()),
            c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr() as *const [i8; 55],
            &89,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
    }
    !ios::fail(rt::virtual_base_const::<ofstream, ios>(file, -3))
}

pub unsafe fn ReadFile(ret: *mut optional_string, path: string_view) {
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    rt::large!(stream, ifstream);
    ifstream::ctor_path_void(stream, &raw const fs_path, ios_base::in_);
    let _stream = rt::guard(stream);
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
        // Using stderr instead of GetStderr() to avoid initialization-order-fiasco
        // when reading files at static init time with
        // `.WithSeeds(fuzztest::ReadFilesFromDirectory(...))`.
        FPrintF_i8_array_i32_39d4(
            *stderr.p(),
            &FormatSpecTemplate_262148_655355_c9f9::new(c"[!] %s:%d: Error reading %s: (%d) %s\n".as_ptr()),
            c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr() as *const [i8; 55],
            &104,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
        *ret = optional_string::__Cr_new_nullopt_t_e9fad(nullopt);
        return;
    }
    rt::large!(buffer, stringstream);
    stringstream::ctor(buffer);
    let _buffer = rt::guard(buffer);
    ostream::op_shl_streambuf_ptr(
        (buffer as *mut u8).add(16) as *mut ostream,
        ifstream::rdbuf(stream) as *mut streambuf,
    );
    {
        rt::temp!(t_1, string);
        stringstream::str__const(t_1.p(), buffer);
        optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, t_1.live());
    }
}

pub unsafe fn IsDirectory(path: string_view) -> bool {
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    is_directory(&raw const fs_path)
}

pub unsafe fn CreateDirectory(path: string_view) -> bool {
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    create_directories(&raw const fs_path)
}

pub unsafe fn ListDirectory(ret: *mut vector_string, path: string_view) {
    *ret = vector_string::__Cr_new_5aa64();
    let _output_paths = rt::guard(ret);
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    if !is_directory(&raw const fs_path) {
        _output_paths.forget();
        return;
    }
    {
        let mut range_1 = rt::room!(directory_iterator);
        directory_iterator::ctor(&raw mut range_1, &raw const fs_path);
        let ___range2 = rt::guard(&raw mut range_1);
        let mut begin_1 = begin(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let ___begin2 = rt::guard(&raw mut begin_1);
        let mut end_1 = end(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let ___end2 = rt::guard(&raw mut end_1);
        while op_ne(begin_1, end_1) {
            let entry: *const directory_entry = directory_iterator::op_deref(&raw const begin_1);
            {
                rt::temp!(t_1, string);
                path::string(t_1.p(), directory_entry::path(entry));
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
            directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    _output_paths.forget();
}

pub unsafe fn ListDirectoryRecursively(ret: *mut vector_string, path: string_view) {
    *ret = vector_string::__Cr_new_5aa64();
    let _output_paths = rt::guard(ret);
    let mut fs_path = rt::room!(path);
    path::ctor_string_view_void(
        &raw mut fs_path,
        &string_view::new_i8_ptr_usize(path.__Cr_data_const_6cc5d(), path.__Cr_size_const_ed89c()),
        path::auto_format,
    );
    let _fs_path = rt::guard(&raw mut fs_path);
    {
        let mut range_1 = rt::room!(recursive_directory_iterator);
        recursive_directory_iterator::ctor(
            &raw mut range_1,
            &raw const fs_path,
            directory_options_::follow_directory_symlink,
        );
        let ___range2 = rt::guard(&raw mut range_1);
        let mut begin_1 = crate::lib::__filesystem::recursive_directory_iterator::begin(
            recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(&raw const range_1),
        );
        let ___begin2 = rt::guard(&raw mut begin_1);
        let mut end_1 = crate::lib::__filesystem::recursive_directory_iterator::end(
            recursive_directory_iterator::filesystem_new_recursive_directory_iterator_ref_81a1b(&raw const range_1),
        );
        let ___end2 = rt::guard(&raw mut end_1);
        while crate::lib::__filesystem::recursive_directory_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let entry: *const directory_entry = recursive_directory_iterator::op_deref(&raw const begin_1);
            {
                rt::temp!(t_1, string);
                path::string(t_1.p(), directory_entry::path(entry));
                vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
            }
            recursive_directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    _output_paths.forget();
}

pub unsafe fn WriteDataToDir(ret: *mut string, data: string_view, outdir: string_view) {
    let mut filename = rt::room!(string);
    string::ctor_string_view_0(&raw mut filename, outdir, rt::zeroed!(allocator_i8));
    let _filename = rt::guard(&raw mut filename);
    if *string::back(&raw mut filename) as u8 != b'/' {
        string::op_add_assign(&raw mut filename, b'/' as i8);
    }
    StrAppendFormat_usize(
        &raw mut filename,
        &FormatSpecTemplate_655355::new(c"%016x".as_ptr()),
        &(*(&mut Hash_string_view { _empty: 0 } as *mut Hash_string_view as *const HashImpl_string_view)).call(data),
    );
    if !WriteFile(string::to_string_view(&raw const filename), data) {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    string::__Cr_ctor_string_ref_c350e(ret, &raw mut filename);
}

pub unsafe fn ReadFileOrDirectory(ret: *mut vector_FilePathAndData, file_or_dir: string_view) {
    *ret = vector_FilePathAndData::new();
    let _out = rt::guard(ret);
    let try_append_file = ReadFileOrDirectory_Lambda { out: ret };
    if IsDirectory(file_or_dir) {
        {
            let mut range_1 = rt::room!(vector_string);
            ListDirectoryRecursively(&raw mut range_1, file_or_dir);
            let ___range3 = rt::guard(&raw mut range_1);
            for path in rt::each(
                vector_string::__Cr_begin_03773(&raw mut range_1).__i_,
                vector_string::__Cr_end_a9b74(&raw mut range_1).__i_,
            ) {
                if !IsDirectory(string::to_string_view(path)) {
                    {
                        rt::temp!(t_1, string);
                        string::__Cr_ctor_string_ref_366d5(t_1.p(), path);
                        ReadFileOrDirectory_Lambda::call(&raw const try_append_file, t_1.live());
                    }
                }
            }
        }
    } else {
        {
            rt::temp!(t_2, string);
            string::ctor_string_view_0(t_2.p(), file_or_dir, rt::zeroed!(allocator_i8));
            ReadFileOrDirectory_Lambda::call(&raw const try_append_file, t_2.live());
        }
    }
    _out.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadFileOrDirectory_Lambda {
    pub out: *mut vector_FilePathAndData,
}

impl ReadFileOrDirectory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, path: *mut string) {
        let mut contents = rt::room!(optional_string);
        ReadFile(&raw mut contents, string::to_string_view(path));
        let _contents = rt::guard(&raw mut contents);
        if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const contents.base.base.base.base.base) {
            {
                rt::temp!(t_1, FilePathAndData);
                vector_FilePathAndData::push_back((*this).out, {
                    let v_2 = t_1.p();
                    string::__Cr_ctor_string_ref_c350e(&raw mut (*v_2).path, path);
                    string::__Cr_ctor_string_ref_c350e(
                        &raw mut (*v_2).data,
                        optional_string::__Cr_op_deref_8257c(&raw mut contents),
                    );
                    t_1.live()
                });
            }
        }
    }
}

pub unsafe fn Basename(filename: string_view) -> string_view {
    let last_slash_pos: usize = filename.find_last_of_i8_ptr(c"/\\".as_ptr(), usize::MAX);
    if last_slash_pos == usize::MAX {
        filename
    } else {
        filename.__Cr_substr_usize_usize_const_620df(last_slash_pos.wrapping_add(1), usize::MAX)
    }
}

pub unsafe fn ReadFilesFromDirectory(ret: *mut vector_tuple_string, dir: string_view) {
    let mut files = rt::room!(vector_FilePathAndData);
    ReadFileOrDirectory(
        &raw mut files,
        string_view::new_i8_ptr_usize(dir.__Cr_data_const_6cc5d(), dir.__Cr_size_const_ed89c()),
    );
    let _files = rt::guard(&raw mut files);
    *ret = vector_tuple_string::new();
    let _out = rt::guard(ret);
    vector_tuple_string::reserve(ret, vector_FilePathAndData::size(&raw const files));
    for file in
        rt::each(vector_FilePathAndData::begin(&raw mut files).__i_, vector_FilePathAndData::end(&raw mut files).__i_)
    {
        {
            rt::temp!(t_1, tuple_string);
            make_tuple_string_ref(t_1.p(), &raw const (*file).data);
            vector_tuple_string::push_back(ret, t_1.live());
        }
    }
    _out.forget();
}

// TODO(b/348702296): Consider merging with `fuzztest::internal::ReadShard()`.
pub unsafe fn ForEachSerializedInput(
    file_paths: Span_const_string,
    consume: absl_FunctionRef_fn_e1379,
    timeout: Duration,
) {
    let mut total_loaded_inputs: i32 = 0;
    let mut total_invalid_inputs: i32 = 0;
    let start_time = Now();
    for file_path in rt::each(file_paths.begin(), file_paths.end()) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !RemotePathExists(string::to_string_view(file_path)) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    218,
                    c"fuzztest::internal::RemotePathExists(file_path)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    op_shl(
                        LogMessage::op_shl_11(
                            LogMessage::op_shl_40(
                                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                                c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                            ),
                            c"File path ".as_ptr() as *const [i8; 11],
                        ),
                        file_path,
                    ),
                    c" does not exist.".as_ptr() as *const [i8; 17],
                ));
            }
        }
        {
            rt::temp!(t_2, LogMessageFatal);
            if RemotePathIsDirectory(string::to_string_view(file_path)) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    220,
                    c"!fuzztest::internal::RemotePathIsDirectory(file_path)".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_17(
                    op_shl(
                        LogMessage::op_shl_11(
                            LogMessage::op_shl_40(
                                LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                                c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                            ),
                            c"File path ".as_ptr() as *const [i8; 11],
                        ),
                        file_path,
                    ),
                    c" is a directory.".as_ptr() as *const [i8; 17],
                ));
            }
        }
        let mut loaded_inputs_from_file: i32 = 0;
        let mut invalid_inputs_from_file: i32 = 0;
        // The reader cannot be reused for multiple files because of the way it
        // handles its internal state. So we instantiate a new reader for each file.
        let mut reader = DefaultBlobFileReaderFactory();
        let _reader = rt::guard(&raw mut reader);
        if {
            rt::temp!(t_3, Status);
            let this_4 = reader.op_arrow();
            ((**(this_4 as *const *const BlobFileReader_vtable)).Open)(
                t_3.p(),
                this_4,
                string::to_string_view(file_path),
            );
            Status::ok(t_3.live())
        } {
            let mut blob = Span_const_u8::new();
            let mut blob_idx: i32 = 0;
            while {
                rt::temp!(t_5, Status);
                let this_6 = reader.op_arrow();
                ((**(this_6 as *const *const BlobFileReader_vtable)).Read)(t_5.p(), this_6, &raw mut blob);
                Status::ok(t_5.live())
            } {
                {
                    if op_gt_Duration(op_sub(Now(), start_time), timeout) {
                        FPrintF_i32_string(
                            GetStderr(),
                            &FormatSpecTemplate_655355_524292::new(
                                c"[!] Timeout reached while processing input at index %d in file %s.\n".as_ptr(),
                            ),
                            &raw const blob_idx,
                            file_path,
                        );
                        break;
                    }
                    let mut result = rt::room!(Status);
                    {
                        rt::temp!(t_7, string);
                        absl_FunctionRef_fn_e1379::call(
                            &raw mut result,
                            consume,
                            string::to_string_view(file_path),
                            optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(blob_idx),
                            {
                                string::ctor_string_view_0(t_7.p(), AsStringView(blob), rt::zeroed!(allocator_i8));
                                t_7.live()
                            },
                        );
                    }
                    let _result = rt::guard(&raw mut result);
                    if Status::ok(&raw const result) {
                        loaded_inputs_from_file = loaded_inputs_from_file.wrapping_add(1);
                    } else {
                        invalid_inputs_from_file = invalid_inputs_from_file.wrapping_add(1);
                        FPrintF_i32_string_string_view(
                            GetStderr(),
                            &FormatSpecTemplate_655355_524292_524292::new(
                                c"[!] Invalid input at index %d in file %s: %s\n".as_ptr(),
                            ),
                            &raw const blob_idx,
                            file_path,
                            &Status::message(&raw const result),
                        );
                    }
                }
                blob_idx = blob_idx.wrapping_add(1);
            }
        }
        if op_gt_Duration(op_sub(Now(), start_time), timeout) {
            FPrintF_string(
                GetStderr(),
                &FormatSpecTemplate_524292::new(c"[!] Timeout reached while processing input %s.\n".as_ptr()),
                file_path,
            );
            break;
        }
        if loaded_inputs_from_file.wrapping_add(invalid_inputs_from_file) > 0 {
            // The file was a blob file and we read some inputs from it.
            FPrintF_i32_i32_string(
                GetStderr(),
                &FormatSpecTemplate_655355_655355_524292::new(
                    c"[*] Loaded %d inputs and ignored %d invalid inputs from %s.\n".as_ptr(),
                ),
                &raw const loaded_inputs_from_file,
                &raw const invalid_inputs_from_file,
                file_path,
            );
            total_loaded_inputs = total_loaded_inputs.wrapping_add(loaded_inputs_from_file);
            total_invalid_inputs = total_invalid_inputs.wrapping_add(invalid_inputs_from_file);
            continue;
        }
        // The file was not a blob file (or, unlikely, it was an empty blob file);
        // read its contents directly.
        // TODO(b/349115475): Currently, we cannot distinguish between an empty blob
        // file and a file that is not a blob file. Once we can, we should not fall
        // back to reading the file directly if it is an empty blob file.
        let mut contents = rt::room!(string);
        string::ctor(&raw mut contents);
        let _contents = rt::guard(&raw mut contents);
        let mut get_contents_status = rt::room!(Status);
        RemoteFileGetContents(&raw mut get_contents_status, string::to_string_view(file_path), &raw mut contents);
        let _get_contents_status = rt::guard(&raw mut get_contents_status);
        {
            rt::temp!(t_8, LogMessageFatal);
            if !Status::ok(&raw const get_contents_status) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_8.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    275,
                    c"get_contents_status.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                    LogMessage::op_shl_11(
                        op_shl(
                            LogMessage::op_shl_33(
                                LogMessage::op_shl_40(
                                    LogMessage::InternalStream(t_8.live() as *mut LogMessage),
                                    c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                                ),
                                c"RemoteFileGetContents failed on ".as_ptr() as *const [i8; 33],
                            ),
                            file_path,
                        ),
                        c", status: ".as_ptr() as *const [i8; 11],
                    ),
                    Status::message(&raw const get_contents_status),
                ));
            }
        }
        let mut result = rt::room!(Status);
        {
            rt::temp!(t_9, string);
            absl_FunctionRef_fn_e1379::call(
                &raw mut result,
                consume,
                string::to_string_view(file_path),
                optional_i32::__Cr_new_nullopt_t_c84d6(nullopt),
                {
                    string::__Cr_ctor_string_ref_c350e(t_9.p(), &raw mut contents);
                    t_9.live()
                },
            );
        }
        let _result_2 = rt::guard(&raw mut result);
        if Status::ok(&raw const result) {
            total_loaded_inputs = total_loaded_inputs.wrapping_add(1);
        } else {
            total_invalid_inputs = total_invalid_inputs.wrapping_add(1);
            FPrintF_string_string_view(
                GetStderr(),
                &FormatSpecTemplate_524292_524292::new(c"[!] Invalid input file %s: %s\n".as_ptr()),
                file_path,
                &Status::message(&raw const result),
            );
        }
    }
    // Print stats if we attempted to load something.
    if total_loaded_inputs != 0 || total_invalid_inputs != 0 {
        FPrintF_i32_i32(
            GetStderr(),
            &FormatSpecTemplate_655355_655355::new(
                c"[*] In total, loaded %d inputs and ignored %d invalid inputs.\n".as_ptr(),
            ),
            &raw const total_loaded_inputs,
            &raw const total_invalid_inputs,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilePathAndData {
    pub path: string,
    pub data: string,
}

impl rt::Destroy for FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePathAndData) { FilePathAndData::dtor(this) }
}

impl FilePathAndData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).path, &raw mut (*p1).path);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).data, &raw mut (*p1).data);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).data);
        string::dtor(&raw mut (*this).path);
    }
}

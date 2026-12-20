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

use crate::imports::{__errno_location, construct_with_file_and_failure_msg, now, shl, shl_string_view, stderr, strerror};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::filesystem;
use crate::lib::absl::functional::function_ref::FunctionRef_2;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate655355_262148_524292,
};
use crate::lib::absl::strings::str_format::{
    f_print_f, f_print_f_format_spec_template, f_print_f_io_file, str_append_format,
};
use crate::lib::absl::time::time::{Duration, gt, sub_time};
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, create_directories, directory_entry, directory_iterator, directory_options_,
    end_recursive_directory_iterator, is_directory_path, ne, ne_recursive_directory_iterator, path,
    recursive_directory_iterator,
};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::ostream::{ostream, print_string_view};
use crate::lib::sstream::stringstream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_i8;
use crate::test_::unittests::copies::lib::tuple::{TupleStringBasicStringI8, make_tuple_string};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::common::blob_file::{BlobFileReader, default_blob_file_reader_factory};
use crate::third_party::fuzztest::src::common::defs::as_string_view;
use crate::third_party::fuzztest::src::common::remote_file::remote_file_get_contents_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{remote_path_exists, remote_path_is_directory};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::get_stderr;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilePathAndData {
    pub path: string,
    pub data: string,
}

impl FilePathAndData {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { path: string::new_move(&raw mut (*other).path), data: string::new_move(&raw mut (*other).data) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).data);
        string::destroy(&raw mut (*this).path);
    }
}

rt::forward!(FilePathAndData as NewWithZone<*mut FilePathAndData, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(FilePathAndData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePathAndData) { FilePathAndData::destroy(this) }
}

/// Writes `contents` to the file at `path`.  Returns true on success, false
/// otherwise.
pub unsafe fn write_file(path: string_view, contents: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    // Just in case the directory does not currently exist.
    // If it does, this is a noop.
    {
        rt::temp!(t, path);
        rt::temp!(t_2, string);
        path::string(t_2.p(), {
            path::parent_path(t.p(), fs_path);
            t.live()
        });
        create_directory(string::to_string_view(t_2.live()));
    }
    rt::object!(file = ofstream::construct_with_p(fs_path, ios_base::OUT));
    print_string_view(file as *mut ostream, contents);
    ofstream::close(file);
    if !ios::good(rt::virtual_base_const::<ofstream, ios>(file, -3)) {
        f_print_f_i8(
            get_stderr(),
            &FormatSpecTemplate655355_262148_524292::new(c"[!] %s:%d: Error writing %s: (%d) %s\n".as_ptr()),
            rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0"),
            &89,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
    }
    !ios::fail(rt::virtual_base_const::<ofstream, ios>(file, -3))
}

/// Returns the contents of the file at `path` or std::nullopt on failure.
pub unsafe fn read_file(ret: *mut OptionalStringBasicString, path: string_view) {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    rt::object!(stream = ifstream::construct(fs_path, ios_base::IN));
    if !ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3)) {
        // Using stderr instead of get_stderr() to avoid initialization-order-fiasco
        // when reading files at static init time with
        // `.WithSeeds(fuzztest::read_files_from_directory(...))`.
        f_print_f_i8(
            *stderr.p(),
            &FormatSpecTemplate655355_262148_524292::new(c"[!] %s:%d: Error reading %s: (%d) %s\n".as_ptr()),
            rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0"),
            &104,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(buffer = stringstream::construct());
    ostream::shl_streambuf(
        (buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        ifstream::rdbuf(stream) as *mut streambuf,
    );
    *ret = {
        rt::temp!(t, string);
        stringstream::str(t.p(), buffer);
        OptionalStringBasicString::from_v(t.live())
    };
}

/// Returns true if `path` is a directory, false otherwise.
pub unsafe fn is_directory(path: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    is_directory_path(fs_path)
}

/// Creates directory at `path`, *recursively* creating parent directories if
/// necessary. Returns true on success, false otherwise.
pub unsafe fn create_directory(path: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    create_directories(fs_path)
}

/// Returns a list of top-level paths under `path`. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory(ret: *mut vector<string, allocator<string>>, path: string_view) {
    *ret = vector::<string, allocator<string>>::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    if !is_directory_path(fs_path) {
        core::mem::forget(_output_paths);
        return;
    }
    {
        let mut range = rt::room!(directory_iterator);
        directory_iterator::construct(&raw mut range, fs_path);
        let _range = rt::guard(&raw mut range);
        rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(range)));
        rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(range)));
        while ne(begin, end) {
            let entry = directory_iterator::deref(&raw const begin);
            {
                rt::temp!(t, string);
                path::string(t.p(), directory_entry::path(entry));
                vector::<string, allocator<string>>::push_back(ret, t.live());
            }
            directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_output_paths);
}

/// Returns all paths under `path` *recursively*. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory_recursively(ret: *mut vector<string, allocator<string>>, path: string_view) {
    *ret = vector::<string, allocator<string>>::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_s(path.data(), path.size()))
    );
    {
        rt::object!(
            range = recursive_directory_iterator::construct(fs_path, directory_options_::FOLLOW_DIRECTORY_SYMLINK)
        );
        rt::scoped!(
            recursive_directory_iterator,
            begin = begin_recursive_directory_iterator(recursive_directory_iterator::new_copy(range))
        );
        rt::scoped!(
            recursive_directory_iterator,
            end = end_recursive_directory_iterator(recursive_directory_iterator::new_copy(range))
        );
        while ne_recursive_directory_iterator(&raw const begin, &raw const end) {
            let entry = recursive_directory_iterator::deref(&raw const begin);
            {
                rt::temp!(t, string);
                path::string(t.p(), directory_entry::path(entry));
                vector::<string, allocator<string>>::push_back(ret, t.live());
            }
            recursive_directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_output_paths);
}

/// Write `data` to its hash-based filename in `dir`. Returns the `dir`-appended
/// path to the file.
pub unsafe fn write_data_to_dir(ret: *mut string, data: string_view, outdir: string_view) {
    rt::scoped!(string, filename = string::with_t(outdir, rt::zeroed!(allocator<i8>)));
    if *string::back_mut(&raw mut filename) as u8 != b'/' {
        string::add_assign_i8(&raw mut filename, b'/' as i8);
    }
    str_append_format::<655355, usize>(
        &raw mut filename,
        &FormatSpecTemplate::<655355>::new(c"%016x".as_ptr()),
        &HashImpl::<string_view> { _empty: 0, _of: std::marker::PhantomData }.call::<string_view>(data),
    );
    if !write_file(string::to_string_view(&raw const filename), data) {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret = string::new_move(&raw mut filename);
}

/// If `file_or_dir` is a directory, returns a list of its files' paths and
/// contents *recursively*. If `file_or_dir` is a file, returns a singleton list
/// with its path and content. In all other cases, returns an empty list.
pub unsafe fn read_file_or_directory(
    ret: *mut vector<FilePathAndData, allocator<FilePathAndData>>,
    file_or_dir: string_view,
) {
    *ret = vector::<FilePathAndData, allocator<FilePathAndData>>::new();
    let _out = rt::guard(ret);
    let try_append_file = move |path: *mut string| {
        rt::object!(OptionalStringBasicString, contents = read_file(string::to_string_view(path)));
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*contents).base.base.base.base.base,
        ) {
            vector::<FilePathAndData, allocator<FilePathAndData>>::push_back_move_6(
                ret,
                &mut rt::scoped(FilePathAndData {
                    path: string::new_move(path),
                    data: string::new_move(OptionalStringBasicString::deref_move(contents)),
                })
                .0,
            );
        }
    };
    if is_directory(file_or_dir) {
        {
            rt::object!(vector<string, allocator<string>>, range = list_directory_recursively(file_or_dir));
            for path in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                if !is_directory(string::to_string_view(path)) {
                    try_append_file(&mut rt::scoped(string::new_copy(path)).0);
                }
            }
        }
    } else {
        try_append_file(&mut rt::scoped(string::with_t(file_or_dir, rt::zeroed!(allocator<i8>))).0);
    }
    core::mem::forget(_out);
}

/// Returns the basename of `filename`.
pub unsafe fn basename(filename: string_view) -> string_view {
    let last_slash_pos = filename.find_last_of_str(c"/\\".as_ptr(), usize::MAX);
    if last_slash_pos == usize::MAX { filename } else { filename.substr_i8(last_slash_pos + 1, usize::MAX) }
}

/// Reads files as strings from the directory `dir` and returns a vector usable
/// by .WithSeeds().
pub unsafe fn read_files_from_directory(
    ret: *mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
    dir: string_view,
) {
    rt::object!(vector<FilePathAndData, allocator<FilePathAndData>>, files = read_file_or_directory(string_view::with_s(dir.data(), dir.size())));
    *ret = vector::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::new();
    let _out = rt::guard(ret);
    vector::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::reserve(
        ret,
        vector::<FilePathAndData, allocator<FilePathAndData>>::size(files),
    );
    for file in rt::each(
        vector::<FilePathAndData, allocator<FilePathAndData>>::begin_mut(files).__i,
        vector::<FilePathAndData, allocator<FilePathAndData>>::end_mut(files).__i,
    ) {
        {
            rt::temp!(t, TupleStringBasicStringI8);
            make_tuple_string(t.p(), &raw const (*file).data);
            vector::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::push_back(ret, t.live());
        }
    }
    core::mem::forget(_out);
}

/// Iterates over all serialized inputs in `file_paths` (not directory paths) and
/// calls `consume` on each one. Supports both blob files containing multiple
/// blobs, in which case `consume` is called for each blob, and individual files,
/// in which case `consume` is called on the file's contents. Ignores invalid
/// files. CHECK-fails if `file_paths` contains paths that don't exist or if it
/// contains a directory. When `timeout` is reached before calling the `consume`
/// on an input, the iteration stops (the rest of the inputs won't be consumed).
///
/// `consume` is a function that takes a file path, an optional blob index in the
/// file (for blob files), and an input in the given file at the given blob index
/// (if applicable). It returns an `absl::Status` indicating whether the input
/// was successfully consumed.
/// TODO(b/348702296): Consider merging with `fuzztest::internal::ReadShard()`.
pub unsafe fn for_each_serialized_input(file_paths: Span<string>, consume: FunctionRef_2, timeout: Duration) {
    let mut total_loaded_inputs: i32 = 0;
    let mut total_invalid_inputs: i32 = 0;
    let start_time = now();
    for file_path in rt::each(file_paths.begin(), file_paths.end()) {
        {
            rt::temp!(t, LogMessageFatal);
            if !remote_path_exists(string::to_string_view(file_path)) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    218,
                    c"fuzztest::internal::RemotePathExists(file_path)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    shl(
                        LogMessage::shl_i8::<11>(
                            LogMessage::shl_i8::<40>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                            ),
                            rt::literal(b"File path \0"),
                        ),
                        file_path,
                    ),
                    rt::literal(b" does not exist.\0"),
                ));
            }
        }
        {
            rt::temp!(t, LogMessageFatal);
            if !!remote_path_is_directory(string::to_string_view(file_path)) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    220,
                    c"!fuzztest::internal::RemotePathIsDirectory(file_path)".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                    shl(
                        LogMessage::shl_i8::<11>(
                            LogMessage::shl_i8::<40>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                            ),
                            rt::literal(b"File path \0"),
                        ),
                        file_path,
                    ),
                    rt::literal(b" is a directory.\0"),
                ));
            }
        }
        let mut loaded_inputs_from_file: i32 = 0;
        let mut invalid_inputs_from_file: i32 = 0;
        // The reader cannot be reused for multiple files because of the way it
        // handles its internal state. So we instantiate a new reader for each file.
        rt::scoped!(unique_ptr<BlobFileReader, default_delete<BlobFileReader>>, reader = default_blob_file_reader_factory());
        if {
            rt::temp!(t, Status);
            BlobFileReader::open(t.p(), reader.arrow(), string::to_string_view(file_path));
            Status::ok(t.live())
        } {
            let mut blob = <Span<u8>>::new();
            let mut blob_idx: i32 = 0;
            while {
                rt::temp!(t, Status);
                BlobFileReader::read(t.p(), reader.arrow(), &raw mut blob);
                Status::ok(t.live())
            } {
                {
                    if gt(sub_time(now(), start_time), timeout) {
                        f_print_f_format_spec_template::<655355, 524292, *const i32, string, i32>(
                            get_stderr(),
                            &FormatSpecTemplate2::<655355, 524292>::new(
                                c"[!] Timeout reached while processing input at index %d in file %s.\n".as_ptr(),
                            ),
                            &raw const blob_idx,
                            file_path,
                        );
                        break;
                    }
                    let mut result = rt::room!(Status);
                    FunctionRef_2::call_string_view_string(
                        &raw mut result,
                        consume,
                        string::to_string_view(file_path),
                        optional::<i32>::from_v_ref(blob_idx),
                        &mut rt::scoped(string::with_t(as_string_view(blob), rt::zeroed!(allocator<i8>))).0,
                    );
                    let _result = rt::guard(&raw mut result);
                    if Status::ok(&raw const result) {
                        loaded_inputs_from_file = loaded_inputs_from_file.wrapping_add(1);
                    } else {
                        invalid_inputs_from_file = invalid_inputs_from_file.wrapping_add(1);
                        f_print_f_io_file::<524292, string, string_view>(
                            get_stderr(),
                            &FormatSpecTemplate3::<655355, 524292, 524292>::new(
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
        if gt(sub_time(now(), start_time), timeout) {
            f_print_f::<524292, string>(
                get_stderr(),
                &FormatSpecTemplate::<524292>::new(c"[!] Timeout reached while processing input %s.\n".as_ptr()),
                file_path,
            );
            break;
        }
        if loaded_inputs_from_file.wrapping_add(invalid_inputs_from_file) > 0 {
            // The file was a blob file and we read some inputs from it.
            f_print_f_io_file::<655355, i32, string>(
                get_stderr(),
                &FormatSpecTemplate3::<655355, 655355, 524292>::new(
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
        rt::scoped!(string, contents = string::new());
        rt::object!(
            Status,
            get_contents_status = remote_file_get_contents_string(string::to_string_view(file_path), &raw mut contents)
        );
        {
            rt::temp!(t, LogMessageFatal);
            if !Status::ok(get_contents_status) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                    275,
                    c"get_contents_status.ok()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(shl_string_view(
                    LogMessage::shl_i8::<11>(
                        shl(
                            LogMessage::shl_i8::<33>(
                                LogMessage::shl_i8::<40>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                ),
                                rt::literal(b"RemoteFileGetContents failed on \0"),
                            ),
                            file_path,
                        ),
                        rt::literal(b", status: \0"),
                    ),
                    Status::message(get_contents_status),
                ));
            }
        }
        let mut result = rt::room!(Status);
        FunctionRef_2::call_string_view_string(
            &raw mut result,
            consume,
            string::to_string_view(file_path),
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
            &mut rt::scoped(string::new_move(&raw mut contents)).0,
        );
        let _result = rt::guard(&raw mut result);
        if Status::ok(&raw const result) {
            total_loaded_inputs = total_loaded_inputs.wrapping_add(1);
        } else {
            total_invalid_inputs = total_invalid_inputs.wrapping_add(1);
            f_print_f_format_spec_template::<524292, 524292, *const string, string_view, string>(
                get_stderr(),
                &FormatSpecTemplate2::<524292, 524292>::new(c"[!] Invalid input file %s: %s\n".as_ptr()),
                file_path,
                &Status::message(&raw const result),
            );
        }
    }
    // Print stats if we attempted to load something.
    if total_loaded_inputs != 0 || total_invalid_inputs != 0 {
        f_print_f_format_spec_template::<655355, 655355, *const i32, i32, i32>(
            get_stderr(),
            &FormatSpecTemplate2::<655355, 655355>::new(
                c"[*] In total, loaded %d inputs and ignored %d invalid inputs.\n".as_ptr(),
            ),
            &raw const total_loaded_inputs,
            &raw const total_invalid_inputs,
        );
    }
}

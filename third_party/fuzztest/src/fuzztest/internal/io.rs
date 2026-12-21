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

use std::marker::PhantomData;
use crate::imports::{__errno_location, construct_with_file_and_failure_msg, now, shl, shl_string_view, stderr, strerror};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::filesystem;
use crate::lib::absl::functional::function_ref::FunctionRef_2;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate655355_786440,
};
use crate::lib::absl::strings::str_format::{fprintf, fprintf_with_2_args, fprintf_with_arg, str_append_format};
use crate::lib::absl::time::time::{Duration, gt, sub_time};
use crate::lib::absl::types::span::Span;
use crate::lib::filesystem::{
    begin_recursive_directory_iterator, create_directories, directory_iterator, directory_options_,
    end_recursive_directory_iterator, is_directory_path, ne, ne_recursive_directory_iterator, path,
    recursive_directory_iterator,
};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::ostream::{ostream, print_string_view};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::str_format::fprintf_i8;
use crate::test_::unittests::copies::lib::tuple::{TupleStringBasicStringI8, make_tuple_string};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImpl;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::common::blob_file::{BlobFileReader, default_blob_file_reader_factory};
use crate::third_party::fuzztest::src::common::defs::as_string_view;
use crate::third_party::fuzztest::src::common::remote_file::remote_file_get_contents_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{remote_path_exists, remote_path_is_directory};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::get_stderr;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilePathAndData {
    pub path: string,
    pub data: string,
}

impl FilePathAndData {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { path: string::new_move(other.path.p()), data: string::new_move(other.data.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.data.destroy();
        self.path.destroy();
    }
}

rt::forward!(FilePathAndData as NewWithZone<Ptr<FilePathAndData>, false, (), (), (), false>: new(other: Ptr<FilePathAndData>) -> Self = Self::new_move);

impl rt::Destroy for FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePathAndData) { FilePathAndData::destroy(&*this) }
}

/// Writes `contents` to the file at `path`.  Returns true on success, false
/// otherwise.
pub unsafe fn write_file(path: string_view, contents: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
    );
    // Just in case the directory does not currently exist.
    // If it does, this is a noop.
    {
        rt::object!(path, t = fs_path.parent_path());
        rt::object!(string, t_2 = t.string());
        create_directory(t_2.to_basic_string_view());
    }
    rt::object!(file = ofstream::construct_with_path(fs_path, ios_base::OUT));
    print_string_view(file.cast(), contents);
    file.close();
    if !rt::virtual_base::<ofstream, ios>(file, -3).good() {
        fprintf_i8(
            get_stderr(),
            Ptr::to(&mut FormatSpecTemplate655355_786440::new(c"[!] %s:%d: Error writing %s: (%d) %s\n".p())),
            Ptr::new(rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0")),
            Ptr::to(&mut 89),
            path.p(),
            Ptr::new(__errno_location()),
            Ptr::new(strerror(*__errno_location())),
        );
    }
    !rt::virtual_base::<ofstream, ios>(file, -3).fail()
}

/// Returns the contents of the file at `path` or std::nullopt on failure.
pub unsafe fn read_file(ret: Ptr<OptionalStringBasicString>, path: string_view) {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
    );
    rt::object!(stream = ifstream::construct(fs_path, ios_base::IN));
    if !rt::virtual_base::<ifstream, ios>(stream, -3).good() {
        // Using stderr instead of get_stderr() to avoid initialization-order-fiasco
        // when reading files at static init time with
        // `.WithSeeds(fuzztest::read_files_from_directory(...))`.
        fprintf_i8(
            *stderr.p(),
            Ptr::to(&mut FormatSpecTemplate655355_786440::new(c"[!] %s:%d: Error reading %s: (%d) %s\n".p())),
            Ptr::new(rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0")),
            Ptr::to(&mut 104),
            path.p(),
            Ptr::new(__errno_location()),
            Ptr::new(strerror(*__errno_location())),
        );
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(buffer = stringstream::construct());
    buffer.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_streambuf(stream.rdbuf().cast());
    *ret.m() = {
        rt::object!(string, t = buffer.str());
        OptionalStringBasicString::from_value(t)
    };
}

/// Returns true if `path` is a directory, false otherwise.
pub unsafe fn is_directory(path: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
    );
    is_directory_path(fs_path)
}

/// Creates directory at `path`, *recursively* creating parent directories if
/// necessary. Returns true on success, false otherwise.
pub unsafe fn create_directory(path: string_view) -> bool {
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
    );
    create_directories(fs_path)
}

/// Returns a list of top-level paths under `path`. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory(ret: Ptr<vector<string, allocator<string>>>, path: string_view) {
    *ret.m() = vector::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
    );
    if !is_directory_path(fs_path) {
        core::mem::forget(_output_paths);
        return;
    }
    {
        let mut range = rt::room!(directory_iterator);
        range.construct(fs_path);
        let _range = rt::guard(range.p());
        rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(range)));
        rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(range)));
        while ne(begin, end) {
            {
                let entry = begin.deref();
                rt::object!(string, t = entry.path().string());
                ret.push_back(t);
            }
            begin.inc();
        }
    }
    core::mem::forget(_output_paths);
}

/// Returns all paths under `path` *recursively*. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory_recursively(ret: Ptr<vector<string, allocator<string>>>, path: string_view) {
    *ret.m() = vector::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct::<string_view, string_view>(string_view::with_value(path.data(), path.size()))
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
        while ne_recursive_directory_iterator(begin.p(), end.p()) {
            {
                let entry = begin.deref();
                rt::object!(string, t = entry.path().string());
                ret.push_back(t);
            }
            begin.inc();
        }
    }
    core::mem::forget(_output_paths);
}

/// Write `data` to its hash-based filename in `dir`. Returns the `dir`-appended
/// path to the file.
pub unsafe fn write_data_to_dir(ret: Ptr<string>, data: string_view, outdir: string_view) {
    rt::scoped!(string, filename = string::with_string_view(outdir, rt::zeroed!(allocator<i8>)));
    if *filename.back_mut() as u8 != b'/' {
        filename.add_assign_i8(b'/' as i8);
    }
    str_append_format(
        filename.p(),
        Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"%016x".p())),
        Ptr::to(&mut HashImpl::<string_view> { _empty: 0, _of: PhantomData }.call(data)),
    );
    if !write_file(filename.to_basic_string_view(), data) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = string::new_move(filename.p());
}

/// If `file_or_dir` is a directory, returns a list of its files' paths and
/// contents *recursively*. If `file_or_dir` is a file, returns a singleton list
/// with its path and content. In all other cases, returns an empty list.
pub unsafe fn read_file_or_directory(
    ret: Ptr<vector<FilePathAndData, allocator<FilePathAndData>>>,
    file_or_dir: string_view,
) {
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    let try_append_file = move |path: Ptr<string>| {
        rt::object!(OptionalStringBasicString, contents = read_file(path.to_basic_string_view()));
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&contents.base) {
            ret.push_back_move_2(Ptr::to(
                &mut rt::scoped(FilePathAndData {
                    path: string::new_move(path),
                    data: string::new_move((*contents).deref_move()),
                })
                .0,
            ));
        }
    };
    if is_directory(file_or_dir) {
        rt::object!(vector<string, allocator<string>>, range = list_directory_recursively(file_or_dir));
        for path in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            if !is_directory(path.to_basic_string_view()) {
                try_append_file(Ptr::to(&mut rt::scoped(string::new_copy(path)).0));
            }
        }
    } else {
        try_append_file(Ptr::to(&mut rt::scoped(string::with_string_view(file_or_dir, rt::zeroed!(allocator<i8>))).0));
    }
    core::mem::forget(_out);
}

/// Returns the basename of `filename`.
pub unsafe fn basename(filename: string_view) -> string_view {
    let last_slash_pos = filename.find_last_of_str(c"/\\".p(), usize::MAX);
    if last_slash_pos == usize::MAX { filename } else { filename.substr_i8(last_slash_pos.wrapping_add(1), usize::MAX) }
}

/// Reads files as strings from the directory `dir` and returns a vector usable
/// by .WithSeeds().
pub unsafe fn read_files_from_directory(
    ret: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>,
    dir: string_view,
) {
    rt::object!(vector<FilePathAndData, allocator<FilePathAndData>>, files = read_file_or_directory(string_view::with_value(dir.data(), dir.size())));
    *ret.m() = vector::new();
    let _out = rt::guard(ret);
    ret.reserve(files.size());
    for file in rt::each(files.begin_mut().__i, files.end_mut().__i) {
        rt::object!(TupleStringBasicStringI8, t = make_tuple_string(file.data.p()));
        ret.push_back(t);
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
        if !remote_path_exists(file_path.to_basic_string_view()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                218,
                c"fuzztest::internal::RemotePathExists(file_path)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                        .shl_i8::<11>(Ptr::new(rt::literal(b"File path \0")))
                        .raw(),
                    file_path.raw(),
                ))
                .shl_i8::<17>(Ptr::new(rt::literal(b" does not exist.\0"))),
            );
        }
        if !!remote_path_is_directory(file_path.to_basic_string_view()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                220,
                c"!fuzztest::internal::RemotePathIsDirectory(file_path)".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                        .shl_i8::<11>(Ptr::new(rt::literal(b"File path \0")))
                        .raw(),
                    file_path.raw(),
                ))
                .shl_i8::<17>(Ptr::new(rt::literal(b" is a directory.\0"))),
            );
        }
        let mut loaded_inputs_from_file: i32 = 0;
        let mut invalid_inputs_from_file: i32 = 0;
        // The reader cannot be reused for multiple files because of the way it
        // handles its internal state. So we instantiate a new reader for each file.
        rt::scoped!(unique_ptr<BlobFileReader, default_delete<BlobFileReader>>, reader = default_blob_file_reader_factory());
        if {
            rt::temp!(t, Status);
            reader.open(t.p(), file_path.to_basic_string_view());
            t.live().ok()
        } {
            let mut blob = Span::<u8>::new();
            let mut blob_idx: i32 = 0;
            while {
                rt::temp!(t, Status);
                reader.read(t.p(), blob.p());
                t.live().ok()
            } {
                {
                    if gt(sub_time(now(), start_time), timeout) {
                        fprintf_with_2_args(
                            get_stderr(),
                            Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(
                                c"[!] Timeout reached while processing input at index %d in file %s.\n".p(),
                            )),
                            blob_idx.p(),
                            file_path,
                        );
                        break;
                    }
                    rt::object!(Status, mut result = consume.call_string_view_string(file_path.to_basic_string_view(), optional_2::from_value_2(blob_idx), Ptr::to(&mut rt::scoped(string::with_string_view(as_string_view(blob), rt::zeroed!(allocator<i8>))).0)));
                    if result.ok() {
                        loaded_inputs_from_file = loaded_inputs_from_file.wrapping_add(1);
                    } else {
                        invalid_inputs_from_file = invalid_inputs_from_file.wrapping_add(1);
                        fprintf(
                            get_stderr(),
                            Ptr::to(&mut FormatSpecTemplate3::<655355, 524292, 524292>::new(
                                c"[!] Invalid input at index %d in file %s: %s\n".p(),
                            )),
                            blob_idx.p(),
                            file_path,
                            Ptr::to(&mut result.message()),
                        );
                    }
                }
                blob_idx = blob_idx.wrapping_add(1);
            }
        }
        if gt(sub_time(now(), start_time), timeout) {
            fprintf_with_arg(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(
                    c"[!] Timeout reached while processing input %s.\n".p(),
                )),
                file_path,
            );
            break;
        }
        if loaded_inputs_from_file.wrapping_add(invalid_inputs_from_file) > 0 {
            // The file was a blob file and we read some inputs from it.
            fprintf(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate3::<655355, 655355, 524292>::new(
                    c"[*] Loaded %d inputs and ignored %d invalid inputs from %s.\n".p(),
                )),
                loaded_inputs_from_file.p(),
                invalid_inputs_from_file.p(),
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
            get_contents_status = remote_file_get_contents_string(file_path.to_basic_string_view(), contents.p())
        );
        if !get_contents_status.ok() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/io.cc".as_ptr(),
                275,
                c"get_contents_status.ok()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                (*shl(
                    t.live()
                        .internal_stream()
                        .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                        .shl_i8::<33>(Ptr::new(rt::literal(b"RemoteFileGetContents failed on \0")))
                        .raw(),
                    file_path.raw(),
                ))
                .shl_i8::<11>(Ptr::new(rt::literal(b", status: \0")))
                .raw(),
                rt::same_bytes(get_contents_status.message()),
            )));
        }
        rt::object!(Status, mut result = consume.call_string_view_string(file_path.to_basic_string_view(), optional_2::<i32>::from_nullopt_t(NULLOPT), Ptr::to(&mut rt::scoped(string::new_move(contents.p())).0)));
        if result.ok() {
            total_loaded_inputs = total_loaded_inputs.wrapping_add(1);
        } else {
            total_invalid_inputs = total_invalid_inputs.wrapping_add(1);
            fprintf_with_2_args(
                get_stderr(),
                Ptr::to(&mut FormatSpecTemplate2::<524292, 524292>::new(c"[!] Invalid input file %s: %s\n".p())),
                file_path,
                Ptr::to(&mut result.message()),
            );
        }
    }
    // Print stats if we attempted to load something.
    if total_loaded_inputs != 0 || total_invalid_inputs != 0 {
        fprintf_with_2_args(
            get_stderr(),
            Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(
                c"[*] In total, loaded %d inputs and ignored %d invalid inputs.\n".p(),
            )),
            total_loaded_inputs.p(),
            total_invalid_inputs.p(),
        );
    }
}

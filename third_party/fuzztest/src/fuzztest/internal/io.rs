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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{__errno_location, construct_with_file_and_failure_msg, now, shl, shl_string_view, stderr, strerror};
use crate::lib::filesystem;
use crate::lib::absl::functional::function_ref::FunctionRef_2;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate262148_655355_655355_2, FormatSpecTemplate655355_524292,
    FormatSpecTemplate655355_655355, FormatSpecTemplate_2,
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
use crate::lib::fstream::{basic_ifstream, basic_ofstream};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::{UniquePtrBlobFileReader, allocator};
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional};
use crate::lib::ostream::{basic_ostream, print_string_view};
use crate::lib::sstream::basic_stringstream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple;
use crate::lib::vector::{VectorFilePathAndData, VectorStringAllocator, VectorStringTupleAllocatorI8Allocator};
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_i8;
use crate::test_::unittests::copies::lib::tuple::make_tuple_string;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashImplStringView;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::common::blob_file::{BlobFileReaderVtable, default_blob_file_reader_factory};
use crate::third_party::fuzztest::src::common::defs::as_string_view;
use crate::third_party::fuzztest::src::common::remote_file::remote_file_get_contents_string;
use crate::third_party::fuzztest::src::common::remote_file_oss::{remote_path_exists, remote_path_is_directory};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::get_stderr;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilePathAndData {
    pub path: basic_string<i8>,
    pub data: basic_string<i8>,
}

impl FilePathAndData {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).path, &raw mut (*p1).path);
        <basic_string<i8>>::construct_move(&raw mut (*this).data, &raw mut (*p1).data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).data);
        <basic_string<i8>>::destroy(&raw mut (*this).path);
    }
}

impl ConstructCopy<*mut FilePathAndData, 0, (), (), (), (), (), (), (), (), (), (), 0> for FilePathAndData {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { FilePathAndData::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FilePathAndData::destroy(this) }
}

impl rt::Destroy for FilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePathAndData) { FilePathAndData::destroy(this) }
}

/// Writes `contents` to the file at `path`.  Returns true on success, false
/// otherwise.
pub unsafe fn write_file(
    path: basic_string_view<i8, CharTraitsI8>,
    contents: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
    );
    // Just in case the directory does not currently exist.
    // If it does, this is a noop.
    {
        rt::temp!(t, path);
        rt::temp!(t_2, basic_string<i8>);
        path::string(t_2.p(), {
            path::parent_path(t.p(), fs_path);
            t.live()
        });
        create_directory(<basic_string<i8>>::to_string_view(t_2.live()));
    }
    rt::object!(file = basic_ofstream::construct_with_p(fs_path, ios_base::OUT));
    print_string_view(file as *mut basic_ostream, contents);
    basic_ofstream::close(file);
    if !basic_ios::good(rt::virtual_base_const::<basic_ofstream, basic_ios>(file, -3)) {
        f_print_f_i8(
            get_stderr(),
            &FormatSpecTemplate262148_655355_655355_2::new(c"[!] %s:%d: Error writing %s: (%d) %s\n".as_ptr()),
            rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0"),
            &89,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
    }
    !basic_ios::fail(rt::virtual_base_const::<basic_ofstream, basic_ios>(file, -3))
}

/// Returns the contents of the file at `path` or std::nullopt on failure.
pub unsafe fn read_file(ret: *mut OptionalStringBasicString, path: basic_string_view<i8, CharTraitsI8>) {
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
    );
    rt::object!(stream = basic_ifstream::construct(fs_path, ios_base::IN));
    if !basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(stream, -3)) {
        // Using stderr instead of get_stderr() to avoid initialization-order-fiasco
        // when reading files at static init time with
        // `.WithSeeds(fuzztest::read_files_from_directory(...))`.
        f_print_f_i8(
            *stderr.p(),
            &FormatSpecTemplate262148_655355_655355_2::new(c"[!] %s:%d: Error reading %s: (%d) %s\n".as_ptr()),
            rt::literal(b"../../third_party/fuzztest/src/fuzztest/internal/io.cc\0"),
            &104,
            &raw const path,
            __errno_location(),
            strerror(*__errno_location()),
        );
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(buffer = basic_stringstream::construct());
    basic_ostream::shl_streambuf(
        (buffer as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        basic_ifstream::rdbuf(stream) as *mut basic_streambuf,
    );
    {
        rt::temp!(t, basic_string<i8>);
        basic_stringstream::str(t.p(), buffer);
        OptionalStringBasicString::construct_from_v(ret, t.live());
    }
}

/// Returns true if `path` is a directory, false otherwise.
pub unsafe fn is_directory(path: basic_string_view<i8, CharTraitsI8>) -> bool {
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
    );
    is_directory_path(fs_path)
}

/// Creates directory at `path`, *recursively* creating parent directories if
/// necessary. Returns true on success, false otherwise.
pub unsafe fn create_directory(path: basic_string_view<i8, CharTraitsI8>) -> bool {
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
    );
    create_directories(fs_path)
}

/// Returns a list of top-level paths under `path`. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory(ret: *mut VectorStringAllocator, path: basic_string_view<i8, CharTraitsI8>) {
    *ret = VectorStringAllocator::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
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
                rt::temp!(t, basic_string<i8>);
                path::string(t.p(), directory_entry::path(entry));
                VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
            }
            directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_output_paths);
}

/// Returns all paths under `path` *recursively*. If `path` is not a directory,
/// returns an empty list.
pub unsafe fn list_directory_recursively(ret: *mut VectorStringAllocator, path: basic_string_view<i8, CharTraitsI8>) {
    *ret = VectorStringAllocator::new();
    let _output_paths = rt::guard(ret);
    rt::object!(
        path,
        fs_path = path::construct_from_src::<basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
            basic_string_view::<i8, CharTraitsI8>::with_s(path.data(), path.size())
        )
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
                rt::temp!(t, basic_string<i8>);
                path::string(t.p(), directory_entry::path(entry));
                VectorStringAllocator::push_back_move_string_basic_string(ret, t.live());
            }
            recursive_directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_output_paths);
}

/// Write `data` to its hash-based filename in `dir`. Returns the `dir`-appended
/// path to the file.
pub unsafe fn write_data_to_dir(
    ret: *mut basic_string<i8>,
    data: basic_string_view<i8, CharTraitsI8>,
    outdir: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(basic_string<i8>, filename = <basic_string<i8>>::construct_with_t(outdir, rt::zeroed!(allocator<i8>)));
    if *<basic_string<i8>>::back(filename) as u8 != b'/' {
        <basic_string<i8>>::add_assign_i8(filename, b'/' as i8);
    }
    str_append_format::<655355, usize>(
        filename,
        &FormatSpecTemplate::<655355>::new(c"%016x".as_ptr()),
        &HashImplStringView { _empty: 0, _of: std::marker::PhantomData }
            .call::<basic_string_view<i8, CharTraitsI8>>(data),
    );
    if !write_file(<basic_string<i8>>::to_string_view(filename), data) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::construct_move(ret, filename);
}

/// If `file_or_dir` is a directory, returns a list of its files' paths and
/// contents *recursively*. If `file_or_dir` is a file, returns a singleton list
/// with its path and content. In all other cases, returns an empty list.
pub unsafe fn read_file_or_directory(
    ret: *mut VectorFilePathAndData,
    file_or_dir: basic_string_view<i8, CharTraitsI8>,
) {
    *ret = VectorFilePathAndData::new();
    let _out = rt::guard(ret);
    let try_append_file = ReadFileOrDirectoryClosure { out: ret };
    if is_directory(file_or_dir) {
        {
            rt::object!(VectorStringAllocator, range = list_directory_recursively(file_or_dir));
            for path in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                if !is_directory(<basic_string<i8>>::to_string_view(path)) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_copy(t.p(), path);
                        ReadFileOrDirectoryClosure::call(&raw const try_append_file, t.live());
                    }
                }
            }
        }
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), file_or_dir, rt::zeroed!(allocator<i8>));
            ReadFileOrDirectoryClosure::call(&raw const try_append_file, t.live());
        }
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadFileOrDirectoryClosure {
    pub out: *mut VectorFilePathAndData,
}

impl ReadFileOrDirectoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, path: *mut basic_string<i8>) {
        rt::object!(OptionalStringBasicString, contents = read_file(<basic_string<i8>>::to_string_view(path)));
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*contents).base.base.base.base.base) {
            {
                rt::temp!(t, FilePathAndData);
                VectorFilePathAndData::push_back_move_move_3((*this).out, {
                    let v = t.p();
                    <basic_string<i8>>::construct_move(&raw mut (*v).path, path);
                    <basic_string<i8>>::construct_move(
                        &raw mut (*v).data,
                        OptionalStringBasicString::deref_mut_6(contents),
                    );
                    t.live()
                });
            }
        }
    }
}

/// Returns the basename of `filename`.
pub unsafe fn basename(filename: basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    let last_slash_pos = filename.find_last_of_str(c"/\\".as_ptr(), usize::MAX);
    if last_slash_pos == usize::MAX { filename } else { filename.substr_i8(last_slash_pos + 1, usize::MAX) }
}

/// Reads files as strings from the directory `dir` and returns a vector usable
/// by .WithSeeds().
pub unsafe fn read_files_from_directory(
    ret: *mut VectorStringTupleAllocatorI8Allocator,
    dir: basic_string_view<i8, CharTraitsI8>,
) {
    rt::object!(
        VectorFilePathAndData,
        files = read_file_or_directory(basic_string_view::<i8, CharTraitsI8>::with_s(dir.data(), dir.size()))
    );
    *ret = VectorStringTupleAllocatorI8Allocator::new();
    let _out = rt::guard(ret);
    VectorStringTupleAllocatorI8Allocator::reserve(ret, VectorFilePathAndData::size(files));
    for file in rt::each(VectorFilePathAndData::begin(files).__i, VectorFilePathAndData::end(files).__i) {
        {
            rt::temp!(t, tuple<basic_string<i8>>);
            make_tuple_string(t.p(), &raw const (*file).data);
            VectorStringTupleAllocatorI8Allocator::push_back_move_move_7(ret, t.live());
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
pub unsafe fn for_each_serialized_input(file_paths: Span<basic_string<i8>>, consume: FunctionRef_2, timeout: Duration) {
    let mut total_loaded_inputs: i32 = 0;
    let mut total_invalid_inputs: i32 = 0;
    let start_time = now();
    for file_path in rt::each(file_paths.begin(), file_paths.end()) {
        {
            rt::temp!(t, LogMessageFatal);
            if !remote_path_exists(<basic_string<i8>>::to_string_view(file_path)) {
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
            if !!remote_path_is_directory(<basic_string<i8>>::to_string_view(file_path)) {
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
        rt::scoped!(UniquePtrBlobFileReader, reader = default_blob_file_reader_factory());
        if {
            rt::temp!(t, Status);
            let object = reader.arrow();
            ((**(object as *const *const BlobFileReaderVtable)).open)(
                t.p(),
                object,
                <basic_string<i8>>::to_string_view(file_path),
            );
            Status::ok(t.live())
        } {
            let mut blob = <Span<u8>>::new();
            let mut blob_idx: i32 = 0;
            while {
                rt::temp!(t, Status);
                let object = reader.arrow();
                ((**(object as *const *const BlobFileReaderVtable)).read)(t.p(), object, &raw mut blob);
                Status::ok(t.live())
            } {
                {
                    if gt(sub_time(now(), start_time), timeout) {
                        f_print_f_format_spec_template::<655355, 524292, *const i32, basic_string<i8>, i32>(
                            get_stderr(),
                            &FormatSpecTemplate_2::<655355, 524292>::new(
                                c"[!] Timeout reached while processing input at index %d in file %s.\n".as_ptr(),
                            ),
                            &raw const blob_idx,
                            file_path,
                        );
                        break;
                    }
                    let mut result = rt::room!(Status);
                    {
                        rt::temp!(t, basic_string<i8>);
                        FunctionRef_2::call_string_view(
                            &raw mut result,
                            consume,
                            <basic_string<i8>>::to_string_view(file_path),
                            optional::<i32>::from_v_ref(blob_idx),
                            {
                                <basic_string<i8>>::construct_with_t(
                                    t.p(),
                                    as_string_view(blob),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                        );
                    }
                    let _result = rt::guard(&raw mut result);
                    if Status::ok(&raw const result) {
                        loaded_inputs_from_file = loaded_inputs_from_file.wrapping_add(1);
                    } else {
                        invalid_inputs_from_file = invalid_inputs_from_file.wrapping_add(1);
                        f_print_f_io_file::<524292, basic_string<i8>, basic_string_view<i8, CharTraitsI8>>(
                            get_stderr(),
                            &FormatSpecTemplate655355_524292::new(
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
            f_print_f::<524292, basic_string<i8>>(
                get_stderr(),
                &FormatSpecTemplate::<524292>::new(c"[!] Timeout reached while processing input %s.\n".as_ptr()),
                file_path,
            );
            break;
        }
        if loaded_inputs_from_file.wrapping_add(invalid_inputs_from_file) > 0 {
            // The file was a blob file and we read some inputs from it.
            f_print_f_io_file::<655355, i32, basic_string<i8>>(
                get_stderr(),
                &FormatSpecTemplate655355_655355::new(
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
        rt::object!(basic_string<i8>, contents = <basic_string<i8>>::construct());
        rt::object!(
            Status,
            get_contents_status =
                remote_file_get_contents_string(<basic_string<i8>>::to_string_view(file_path), contents)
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
        {
            rt::temp!(t, basic_string<i8>);
            FunctionRef_2::call_string_view(
                &raw mut result,
                consume,
                <basic_string<i8>>::to_string_view(file_path),
                optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
                {
                    <basic_string<i8>>::construct_move(t.p(), contents);
                    t.live()
                },
            );
        }
        let _result = rt::guard(&raw mut result);
        if Status::ok(&raw const result) {
            total_loaded_inputs = total_loaded_inputs.wrapping_add(1);
        } else {
            total_invalid_inputs = total_invalid_inputs.wrapping_add(1);
            f_print_f_format_spec_template::<
                524292,
                524292,
                *const basic_string<i8>,
                basic_string_view<i8, CharTraitsI8>,
                basic_string<i8>,
            >(
                get_stderr(),
                &FormatSpecTemplate_2::<524292, 524292>::new(c"[!] Invalid input file %s: %s\n".as_ptr()),
                file_path,
                &Status::message(&raw const result),
            );
        }
    }
    // Print stats if we attempted to load something.
    if total_loaded_inputs != 0 || total_invalid_inputs != 0 {
        f_print_f_format_spec_template::<655355, 655355, *const i32, i32, i32>(
            get_stderr(),
            &FormatSpecTemplate_2::<655355, 655355>::new(
                c"[*] In total, loaded %d inputs and ignored %d invalid inputs.\n".as_ptr(),
            ),
            &raw const total_loaded_inputs,
            &raw const total_invalid_inputs,
        );
    }
}

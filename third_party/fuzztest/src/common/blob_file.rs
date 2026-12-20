// Copyright 2022 The Centipede Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/common/blob_file.cc, third_party/fuzztest/src/common/blob_file.h

use crate::imports::{construct_with_file, construct_with_file_and_failure_msg, shl_string_view};
use crate::lib::string;
use crate::lib::absl::log::internal::check_op::{as_status, check_eq_impl_usize};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::search;
use crate::lib::iterator::{__wrap_iter, begin, begin_const, end, eq_wrap_iter_wrap_iter, sub_wrap_iter};
use crate::lib::memory::{
    UniquePtrBlobFileReader, UniquePtrBlobFileWriter, UniquePtrDefaultBlobFileReader, UniquePtrSimpleBlobFileReader,
    UniquePtrSimpleBlobFileWriter, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringAllocator, VectorU8VectorAllocator, VectorWasmType};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::make_check_fail_string;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, failed_precondition_error, ok_status, out_of_range_error, unknown_error,
};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::hash;
use crate::third_party::fuzztest::src::common::hash::HASH_LEN;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::{
    remote_file_append, remote_file_close, remote_file_flush, remote_file_open, remote_file_read,
    remote_file_set_write_buffer_size,
};

// Blob is a sequence of bytes, a BlobFile is a sequence of blobs.
// BlobFileReader reads blobs from a BlobFile.
// BlobFileWriter writes blobs to a BlobFile.
// Only one active BlobFileWriter is allowed for a given file.
// Multiple BlobFileReader objects can open the same file, concurrently
// with up to one BlobFileWriter.
// BlobFileReader/BlobFileWriter should have some level of protection against
// failed operations (may vary depending on the implementation).
// Different implementations of BlobFileReader/BlobFileWriter don't have to
// be file-format compatible.

/// Reads blobs from a BlobFile. See the top file comment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileReader {
    pub vptr: *const rt::Table,
}

impl BlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BLOB_FILE_READER_VTABLE.0.0.slots as *const rt::Table } }

    /// Implementations must take care to call their close() in the dtor, unless
    /// the client has already explicitly called it.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileReaderVtable {
    pub destroy: unsafe fn(*mut BlobFileReader),
    pub delete: unsafe fn(*mut BlobFileReader),
    pub open: unsafe fn(*mut Status, *mut BlobFileReader, basic_string_view<i8, CharTraitsI8>),
    pub read: unsafe fn(*mut Status, *mut BlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut BlobFileReader),
}

pub static BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<BlobFileReaderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BlobFileReaderVtable {
        destroy: BlobFileReader::destroy,
        delete: |p0| unsafe {
            BlobFileReader::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        open: |p0, p1, p2| rt::pure_virtual(),
        read: |p0, p1, p2| rt::pure_virtual(),
        close: |p0, p1| rt::pure_virtual(),
    },
},));

/// Writes blobs to a BlobFile. See the top file comment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileWriter {
    pub vptr: *const rt::Table,
}

impl BlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BLOB_FILE_WRITER_VTABLE.0.0.slots as *const rt::Table } }

    /// Implementations must take care to call their close() in the dtor, unless
    /// the client has already explicitly called it.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileWriterVtable {
    pub destroy: unsafe fn(*mut BlobFileWriter),
    pub delete: unsafe fn(*mut BlobFileWriter),
    pub open: unsafe fn(
        *mut Status,
        *mut BlobFileWriter,
        basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
    ),
    pub write: unsafe fn(*mut Status, *mut BlobFileWriter, Span<u8>),
    pub close: unsafe fn(*mut Status, *mut BlobFileWriter),
}

pub static BLOB_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<BlobFileWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BlobFileWriterVtable {
        destroy: BlobFileWriter::destroy,
        delete: |p0| unsafe {
            BlobFileWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        open: |p0, p1, p2, p3| rt::pure_virtual(),
        write: |p0, p1, p2| rt::pure_virtual(),
        close: |p0, p1| rt::pure_virtual(),
    },
},));

pub const MAGIC_LEN: usize = 11;

pub static PACK_BEG_MAGIC: rt::Const<[u8; 12]> =
    rt::Const::new([45, 67, 101, 110, 116, 105, 112, 101, 100, 101, 45, 0]);

pub static PACK_END_MAGIC: rt::Const<[u8; 12]> =
    rt::Const::new([45, 101, 100, 101, 112, 105, 116, 110, 101, 67, 45, 0]);

const _: () = assert!(size_of::<[u8; 12]>() == MAGIC_LEN + 1);

const _: () = assert!(size_of::<[u8; 12]>() == MAGIC_LEN + 1);

// TODO(ussuri): Return more informative statuses, at least with the file path
//  included. That will require adjustments in the test: use
//  `testing::status::status_is` instead of direct `absl::Status` comparisons).

/// Simple implementations of `BlobFileReader` / `BlobFileWriter` based on
/// `pack_bytes_for_append_file()` / `unpack_bytes_from_append_file()`.
/// We expect to eventually replace this code with something more robust,
/// and efficient, e.g. possibly https://github.com/google/riegeli.
/// But the current implementation is fully functional.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileReader {
    pub base: BlobFileReader,
    pub file: *mut RemoteFile,
    pub closed: bool,
    pub unpacked_blobs: VectorU8VectorAllocator,
    pub next_to_read_blob_index: usize,
}

impl SimpleBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: BlobFileReader::new(),
            file: std::ptr::null_mut::<RemoteFile>(),
            closed: false,
            unpacked_blobs: VectorU8VectorAllocator::new(),
            next_to_read_blob_index: 0,
        };
        this.base.vptr = &raw const SIMPLE_BLOB_FILE_READER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SIMPLE_BLOB_FILE_READER_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file.is_null() && !(*this).closed {
            // Virtual resolution is off in dtors, so use a specific close().
            let mut absl_log_internal_check_ok_goo = pair::<*const Status, *const i8>::new_check_pair_construction();
            while {
                rt::temp!(t, Status);
                Self::close(t.p(), this);
                absl_log_internal_check_ok_goo.first = as_status(t.live());
                absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                    rt::EMPTY.as_ptr()
                } else {
                    make_check_fail_string(
                        absl_log_internal_check_ok_goo.first,
                        c"SimpleBlobFileReader::Close() is OK".as_ptr(),
                    )
                };
                !Status::ok(absl_log_internal_check_ok_goo.first)
            } {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                        72,
                        absl_log_internal_check_ok_goo.second,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
                }
            }
        }
        VectorU8VectorAllocator::destroy_2(&raw mut (*this).unpacked_blobs);
        BlobFileReader::destroy(this as *mut BlobFileReader);
    }

    #[inline]
    pub unsafe fn open(ret: *mut Status, this: *mut Self, path: basic_string_view<i8, CharTraitsI8>) {
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    77,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if !(*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    78,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        let mut value_or = rt::room!(StatusOr<*mut RemoteFile>);
        remote_file_open(&raw mut value_or, path, c"r".as_ptr());
        let _value_or = rt::guard(&raw mut value_or);
        if !<StatusOr<*mut RemoteFile>>::ok(&raw const value_or) {
            <StatusOr<*mut RemoteFile>>::status_mut(ret, &raw mut value_or);
            return;
        }
        (*this).file = *OperatorBase::<*mut RemoteFile>::value(&raw mut value_or as *mut OperatorBase<*mut RemoteFile>);
        if (*this).file.is_null() {
            unknown_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"can't open file".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    80,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        // Read the entire file at once.
        // It may be useful to read the file in chunks, but if we are going
        // to migrate to something else, it's not important here.
        rt::scoped!(VectorWasmType, raw_bytes = VectorWasmType::new());
        {
            remote_file_read(ret, (*this).file, &raw mut raw_bytes);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        {
            // close the file here, we won't need it.
            remote_file_close(ret, (*this).file);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        unpack_bytes_from_append_file(
            &raw const raw_bytes,
            &raw mut (*this).unpacked_blobs,
            std::ptr::null_mut::<VectorStringAllocator>(),
        );
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(ret: *mut Status, this: *mut Self, blob: *mut Span<u8>) {
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    93,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"was not open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    94,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).next_to_read_blob_index == VectorU8VectorAllocator::size(&raw const (*this).unpacked_blobs) {
            out_of_range_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"no more blobs".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    96,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        // Clear the previous blob to save RAM.
        if (*this).next_to_read_blob_index != 0 {
            VectorWasmType::clear(VectorU8VectorAllocator::index(
                &raw mut (*this).unpacked_blobs,
                (*this).next_to_read_blob_index.wrapping_sub(1),
            ));
        }
        *blob = <Span<u8>>::from_vector(VectorU8VectorAllocator::index(
            &raw mut (*this).unpacked_blobs,
            (*this).next_to_read_blob_index,
        ));
        (*this).next_to_read_blob_index = (*this).next_to_read_blob_index.wrapping_add(1);
        ok_status(ret);
    }

    /// Closes the file (it must be open).
    #[inline]
    pub unsafe fn close(ret: *mut Status, this: *mut Self) {
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    106,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"was not open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    107,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        (*this).closed = true;
        // Nothing to do here, we've already closed the underlying file (in open()).
        ok_status(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileReaderVtable {
    pub destroy: unsafe fn(*mut SimpleBlobFileReader),
    pub delete: unsafe fn(*mut SimpleBlobFileReader),
    pub open: unsafe fn(*mut Status, *mut SimpleBlobFileReader, basic_string_view<i8, CharTraitsI8>),
    pub read: unsafe fn(*mut Status, *mut SimpleBlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut SimpleBlobFileReader),
}

pub static SIMPLE_BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileReaderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleBlobFileReaderVtable {
            destroy: SimpleBlobFileReader::destroy,
            delete: |p0| unsafe {
                SimpleBlobFileReader::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            open: SimpleBlobFileReader::open,
            read: SimpleBlobFileReader::read,
            close: SimpleBlobFileReader::close,
        },
    },));

/// See SimpleBlobFileReader.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileWriter {
    pub base: BlobFileWriter,
    pub file: *mut RemoteFile,
    pub closed: bool,
}

impl SimpleBlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: BlobFileWriter::new(), file: std::ptr::null_mut::<RemoteFile>(), closed: false };
        this.base.vptr = &raw const SIMPLE_BLOB_FILE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SIMPLE_BLOB_FILE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file.is_null() && !(*this).closed {
            // Virtual resolution is off in dtors, so use a specific close().
            let mut absl_log_internal_check_ok_goo = pair::<*const Status, *const i8>::new_check_pair_construction();
            while {
                rt::temp!(t, Status);
                Self::close(t.p(), this);
                absl_log_internal_check_ok_goo.first = as_status(t.live());
                absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                    rt::EMPTY.as_ptr()
                } else {
                    make_check_fail_string(
                        absl_log_internal_check_ok_goo.first,
                        c"SimpleBlobFileWriter::Close() is OK".as_ptr(),
                    )
                };
                !Status::ok(absl_log_internal_check_ok_goo.first)
            } {
                {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                        126,
                        absl_log_internal_check_ok_goo.second,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
                }
            }
        }
        BlobFileWriter::destroy(this as *mut BlobFileWriter);
    }

    #[inline]
    pub unsafe fn open(
        ret: *mut Status,
        this: *mut Self,
        path: basic_string_view<i8, CharTraitsI8>,
        mode: basic_string_view<i8, CharTraitsI8>,
    ) {
        {
            rt::temp!(t, LogMessageFatal);
            if !(eq(
                mode,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"w".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                mode,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            )) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                    131,
                    c"mode == \"w\" || mode == \"a\"".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                    shl_string_view(
                        LogMessage::shl_i8::<7>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"mode: \0"),
                        ),
                        mode,
                    ),
                    rt::literal(b" \0"),
                ));
            }
        }
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    132,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if !(*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    133,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        let mut value_or = rt::room!(StatusOr<*mut RemoteFile>);
        remote_file_open(&raw mut value_or, path, mode.data());
        let _value_or = rt::guard(&raw mut value_or);
        if !<StatusOr<*mut RemoteFile>>::ok(&raw const value_or) {
            <StatusOr<*mut RemoteFile>>::status_mut(ret, &raw mut value_or);
            return;
        }
        (*this).file = *OperatorBase::<*mut RemoteFile>::value(&raw mut value_or as *mut OperatorBase<*mut RemoteFile>);
        if (*this).file.is_null() {
            unknown_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"can't open file".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    135,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        {
            remote_file_set_write_buffer_size(ret, (*this).file, Self::MAX_BUFFERED_BYTES);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn write(ret: *mut Status, this: *mut Self, blob: Span<u8>) {
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    141,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"was not open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    142,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        rt::object!(VectorWasmType, packed = pack_bytes_for_append_file(blob));
        {
            remote_file_append(ret, (*this).file, <Span<u8>>::from_vector(packed));
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        {
            remote_file_flush(ret, (*this).file);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn close(ret: *mut Status, this: *mut Self) {
        if (*this).closed {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"already closed".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    150,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file.is_null() {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"was not open".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    151,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        (*this).closed = true;
        {
            remote_file_close(ret, (*this).file);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_status_value);
                return;
            }
        }
        ok_status(ret);
    }

    pub const MB: usize = 1024 * 1024;

    pub const MAX_BUFFERED_BYTES: usize = 100 * Self::MB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileWriterVtable {
    pub destroy: unsafe fn(*mut SimpleBlobFileWriter),
    pub delete: unsafe fn(*mut SimpleBlobFileWriter),
    pub open: unsafe fn(
        *mut Status,
        *mut SimpleBlobFileWriter,
        basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
    ),
    pub write: unsafe fn(*mut Status, *mut SimpleBlobFileWriter, Span<u8>),
    pub close: unsafe fn(*mut Status, *mut SimpleBlobFileWriter),
}

pub static SIMPLE_BLOB_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleBlobFileWriterVtable {
            destroy: SimpleBlobFileWriter::destroy,
            delete: |p0| unsafe {
                SimpleBlobFileWriter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            open: SimpleBlobFileWriter::open,
            write: SimpleBlobFileWriter::write,
            close: SimpleBlobFileWriter::close,
        },
    },));

/// Implementation of `BlobFileReader` that can read files written in legacy or
/// Riegeli (https://github.com/google/riegeli) format.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReader {
    pub base: BlobFileReader,
    pub legacy_reader: UniquePtrSimpleBlobFileReader,
}

impl DefaultBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: BlobFileReader::new(),
            legacy_reader: UniquePtrSimpleBlobFileReader::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        };
        this.base.vptr = &raw const DEFAULT_BLOB_FILE_READER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DEFAULT_BLOB_FILE_READER_VTABLE.0.0.slots as *const rt::Table;
        // Virtual resolution is off in dtors, so use a specific close().
        let mut absl_log_internal_check_ok_goo = pair::<*const Status, *const i8>::new_check_pair_construction();
        while {
            rt::temp!(t, Status);
            Self::close(t.p(), this);
            absl_log_internal_check_ok_goo.first = as_status(t.live());
            absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                rt::EMPTY.as_ptr()
            } else {
                make_check_fail_string(
                    absl_log_internal_check_ok_goo.first,
                    c"DefaultBlobFileReader::Close() is OK".as_ptr(),
                )
            };
            !Status::ok(absl_log_internal_check_ok_goo.first)
        } {
            {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                    171,
                    absl_log_internal_check_ok_goo.second,
                );
                rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
            }
        }
        UniquePtrSimpleBlobFileReader::destroy::<(), (), ()>(&raw mut (*this).legacy_reader);
        BlobFileReader::destroy(this as *mut BlobFileReader);
    }

    #[inline]
    pub unsafe fn open(ret: *mut Status, this: *mut Self, path: basic_string_view<i8, CharTraitsI8>) {
        {
            Self::close(ret, this);
            let _s = rt::guard(ret);
            if !Status::ok(ret) {
                core::mem::forget(_s);
                return;
            }
        }
        // Because we fall back to a legacy reader, we can't distinguish between
        // an empty blob file and a file that is not a blob file. Once this behavior
        // changes (e.g., we get rid of the legacy reader), consider b/349115475 and
        // track down places that would benefit from this distinction.
        UniquePtrSimpleBlobFileReader::assign_move::<(), ()>(
            &raw mut (*this).legacy_reader,
            &mut rt::scoped(make_unique::<SimpleBlobFileReader>(SimpleBlobFileReader::new())).0,
        );
        {
            let object = (*this).legacy_reader.arrow();
            SimpleBlobFileReader::open(ret, object, path);
            let _s = rt::guard(ret);
            if !Status::ok(ret) {
                UniquePtrSimpleBlobFileReader::assign_mutrtcvoid(
                    &raw mut (*this).legacy_reader,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                core::mem::forget(_s);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(ret: *mut Status, this: *mut Self, blob: *mut Span<u8>) {
        if (*this).legacy_reader.to_bool() {
            let object = (*this).legacy_reader.arrow();
            SimpleBlobFileReader::read(ret, object, blob);
        } else {
            failed_precondition_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"no reader open".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    210,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn close(ret: *mut Status, this: *mut Self) {
        UniquePtrSimpleBlobFileReader::assign_mutrtcvoid(
            &raw mut (*this).legacy_reader,
            std::ptr::null_mut::<rt::c_void>(),
        );
        ok_status(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReaderVtable {
    pub destroy: unsafe fn(*mut DefaultBlobFileReader),
    pub delete: unsafe fn(*mut DefaultBlobFileReader),
    pub open: unsafe fn(*mut Status, *mut DefaultBlobFileReader, basic_string_view<i8, CharTraitsI8>),
    pub read: unsafe fn(*mut Status, *mut DefaultBlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut DefaultBlobFileReader),
}

pub static DEFAULT_BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<DefaultBlobFileReaderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultBlobFileReaderVtable {
            destroy: DefaultBlobFileReader::destroy,
            delete: |p0| unsafe {
                DefaultBlobFileReader::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            open: DefaultBlobFileReader::open,
            read: DefaultBlobFileReader::read,
            close: DefaultBlobFileReader::close,
        },
    },));

/// Adds a prefix and a postfix to `data` such that the result can be
/// appended to another such packed data and then the operation can be reversed.
/// The purpose is to allow appending blobs of data to a (possibly remote) file
/// such that when reading this file we can separate the blobs.
/// NOTE: The now-default blob file format (Riegeli) doesn't need this, but some
/// external clients continue to use plain blob files and are unlikely to switch
/// (e.g. Chromium).
/// Pack 'data' such that it can be appended to a file and later extracted:
///   * PACK_BEG_MAGIC
///   * hash(data)
///   * data.size() (8 bytes)
///   * data itself
///   * PACK_END_MAGIC
/// Storing the magics and the hash is a precaution against partial writes.
/// unpack_bytes_from_append_file looks for the PACK_BEG_MAGIC and so
/// it will ignore any partially-written data.
///
/// This is simple and efficient, but I wonder if there is a ready-to-use
/// standard open-source alternative. Or should we just use tar?
pub unsafe fn pack_bytes_for_append_file(ret: *mut VectorWasmType, blob: Span<u8>) {
    *ret = VectorWasmType::new();
    let _res = rt::guard(ret);
    rt::object!(basic_string<i8>, hash = hash::hash(blob));
    loop {
        let absl_log_internal_check_op_result =
            check_eq_impl_usize(&<basic_string<i8>>::size(hash), &HASH_LEN, c"hash.size() == kHashLen".as_ptr());
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                450,
                absl_log_internal_check_op_result,
            );
            rt::zeroed!(Voidify).and(LogMessage::internal_stream(t.live() as *mut LogMessage));
        }
    }
    let size = blob.size();
    rt::local!(size_bytes, [u8; size_of::<usize>()]);
    (size_bytes as *mut usize).write_unaligned(size);
    VectorWasmType::insert_with_last_str_u8_2(
        ret,
        __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
        begin_const::<u8, 12>(PACK_BEG_MAGIC.p()),
        begin_const::<u8, 12>(PACK_BEG_MAGIC.p()).add(MAGIC_LEN),
    );
    VectorWasmType::insert_with_last_i8_ptr___wrap_iter(
        ret,
        __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
        <basic_string<i8>>::begin(hash),
        <basic_string<i8>>::end(hash),
    );
    VectorWasmType::insert_with_last_u8_ptr(
        ret,
        __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
        begin::<u8, 8>(size_bytes),
        end::<u8, 8>(size_bytes),
    );
    VectorWasmType::insert_with_last_str_u8_2(
        ret,
        __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
        blob.begin(),
        blob.end(),
    );
    VectorWasmType::insert_with_last_str_u8_2(
        ret,
        __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
        begin_const::<u8, 12>(PACK_END_MAGIC.p()),
        begin_const::<u8, 12>(PACK_END_MAGIC.p()).add(MAGIC_LEN),
    );
    core::mem::forget(_res);
}

/// Unpacks `packed_data` into `unpacked` and `hashes`.
/// `packed_data` is multiple data packed by pack_bytes_for_append_file()
/// and merged together.
/// `unpacked` or `hashes` can be nullptr.
/// Reverse to a sequence of pack_bytes_for_append_file() appended to each other.
pub unsafe fn unpack_bytes_from_append_file(
    packed_data: *const VectorWasmType,
    unpacked: *mut VectorU8VectorAllocator,
    hashes: *mut VectorStringAllocator,
) {
    let mut pos = VectorWasmType::cbegin(packed_data);
    loop {
        pos = search::<__wrap_iter<*const u8>, *const u8>(
            pos,
            VectorWasmType::end_const(packed_data),
            &raw const (*PACK_BEG_MAGIC.p())[0],
            &raw const (*PACK_BEG_MAGIC.p())[11],
        );
        if eq_wrap_iter_wrap_iter::<u8>(pos, VectorWasmType::end_const(packed_data)) {
            return;
        }
        __wrap_iter::<*const u8>::add_assign_2(&raw mut pos, MAGIC_LEN as isize);
        if (sub_wrap_iter::<u8>(VectorWasmType::end_const(packed_data), pos) as usize) < HASH_LEN {
            return;
        }
        rt::object!(
            basic_string<i8>,
            hash = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                pos,
                pos.add(HASH_LEN as isize),
                rt::zeroed!(allocator<i8>)
            )
        );
        __wrap_iter::<*const u8>::add_assign_2(&raw mut pos, HASH_LEN as isize);
        if (sub_wrap_iter::<u8>(VectorWasmType::end_const(packed_data), pos) as usize) < size_of::<usize>() {
            return;
        }
        let size: usize = (pos.deref() as *const usize).read_unaligned();
        __wrap_iter::<*const u8>::add_assign_2(&raw mut pos, size_of::<usize>() as isize);
        if (sub_wrap_iter::<u8>(VectorWasmType::end_const(packed_data), pos) as usize) < size {
            return;
        }
        rt::object!(
            VectorWasmType,
            ba = VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(pos, pos.add(size as isize))
        );
        __wrap_iter::<*const u8>::add_assign_2(&raw mut pos, size as isize);
        if (sub_wrap_iter::<u8>(VectorWasmType::end_const(packed_data), pos) as usize) < MAGIC_LEN {
            return;
        }
        if rt::memcmp(pos.deref() as *const rt::c_void, PACK_END_MAGIC.p() as *const rt::c_void, MAGIC_LEN) != 0 {
            continue;
        }
        __wrap_iter::<*const u8>::add_assign_2(&raw mut pos, MAGIC_LEN as isize);
        if {
            rt::temp!(t, basic_string<i8>);
            hash::hash(t.p(), <Span<u8>>::from_vector(ba));
            !string::eq(hash, t.live())
        } {
            continue;
        }
        if !unpacked.is_null() {
            VectorU8VectorAllocator::push_back_move(unpacked, ba);
        }
        if !hashes.is_null() {
            VectorStringAllocator::push_back_move_string_basic_string(hashes, hash);
        }
    }
}

/// Creates a new object of a default implementation of BlobFileReader.
/// The current default implementation supports reading files in the bespoke
/// legacy or Riegeli (https://github.com/google/riegeli) format.
pub unsafe fn default_blob_file_reader_factory() -> UniquePtrBlobFileReader {
    UniquePtrBlobFileReader::from_unique_ptr::<UniquePtrDefaultBlobFileReader, DefaultBlobFileReader>(
        &mut rt::scoped(make_unique::<DefaultBlobFileReader>(DefaultBlobFileReader::new())).0,
    )
}

/// Creates a new object of a default implementation of BlobFileWriter.
/// If `riegeli` is `true`, the implementation uses Riegeli
/// (https://github.com/google/riegeli).
pub unsafe fn default_blob_file_writer_factory(riegeli: bool) -> UniquePtrBlobFileWriter {
    // CENTIPEDE_DISABLE_RIEGELI
    if riegeli {
        {
            rt::temp!(t, LogMessageFatal);
            construct_with_file(t.p(), c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(), 500);
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<60>(
                LogMessage::internal_stream(t.live() as *mut LogMessage),
                rt::literal(b"Riegeli unavailable: built with --use_riegeli set to false.\0"),
            ));
        }
    } else {
        return UniquePtrBlobFileWriter::from_unique_ptr::<UniquePtrSimpleBlobFileWriter, SimpleBlobFileWriter>(
            &mut rt::scoped(make_unique::<SimpleBlobFileWriter>(SimpleBlobFileWriter::new())).0,
        );
    }
    rt::unreachable()
}

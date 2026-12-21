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

use std::ptr;
use crate::imports::{construct_with_file, construct_with_file_and_failure_msg, shl_string_view};
use crate::lib::absl::log::internal::check_op::check_eq_impl_usize;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::search;
use crate::lib::iterator::{__wrap_iter, begin, end, eq_wrap_iter, sub_wrap_iter};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorU8Vector, vector};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{
    Status, failed_precondition_error, ok_status, out_of_range_error, unknown_error,
};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::hash;
use crate::third_party::fuzztest::src::common::hash::HASH_LEN;
use crate::third_party::fuzztest::src::common::logging::fuzztest_check_ok;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::{
    remote_file_append, remote_file_close, remote_file_flush, remote_file_open, remote_file_read,
    remote_file_set_write_buffer_size,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub vptr: Ptr<rt::Table>,
}

impl BlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BLOB_FILE_READER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BlobFileReaderVtable>>()).delete)(self.p().raw()) }

    /// Implementations must take care to call their close() in the dtor, unless
    /// the client has already explicitly called it.
    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Opens the file `path`.
    #[inline(always)]
    pub unsafe fn open(&self, ret: Ptr<Status>, path: string_view) {
        ((*self.p().cast::<Ptr<BlobFileReaderVtable>>()).open)(ret.raw(), self.p().raw(), path)
    }

    /// Reads one `blob` from an open file.
    /// Implementations must ensure that the memory wrapped by `blob` remains valid
    /// until the next read() or close() call.
    /// Returns absl::out_of_range_error when there are no more blobs to read.
    #[inline(always)]
    pub unsafe fn read(&self, ret: Ptr<Status>, blob: Ptr<Span<u8>>) {
        ((*self.p().cast::<Ptr<BlobFileReaderVtable>>()).read)(ret.raw(), self.p().raw(), blob.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileReaderVtable {
    pub destroy: unsafe fn(*mut BlobFileReader),
    pub delete: unsafe fn(*mut BlobFileReader),
    pub open: unsafe fn(*mut Status, *mut BlobFileReader, string_view),
    pub read: unsafe fn(*mut Status, *mut BlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut BlobFileReader),
}

pub static BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<BlobFileReaderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BlobFileReaderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub vptr: Ptr<rt::Table>,
}

impl BlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BLOB_FILE_WRITER_VTABLE)) } }

    /// Implementations must take care to call their close() in the dtor, unless
    /// the client has already explicitly called it.
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileWriterVtable {
    pub destroy: unsafe fn(*mut BlobFileWriter),
    pub delete: unsafe fn(*mut BlobFileWriter),
    pub open: unsafe fn(*mut Status, *mut BlobFileWriter, string_view, string_view),
    pub write: unsafe fn(*mut Status, *mut BlobFileWriter, Span<u8>),
    pub close: unsafe fn(*mut Status, *mut BlobFileWriter),
}

pub static BLOB_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<BlobFileWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BlobFileWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

const _: () = assert!(rt::len(PACK_BEG_MAGIC.p()) == MAGIC_LEN + 1);

const _: () = assert!(rt::len(PACK_END_MAGIC.p()) == MAGIC_LEN + 1);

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
    pub file: Ptr<RemoteFile>,
    pub closed: bool,
    pub unpacked_blobs: VectorU8Vector,
    pub next_to_read_blob_index: usize,
}

rt::derives!(SimpleBlobFileReader, base: BlobFileReader);

impl SimpleBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: BlobFileReader::new(),
            file: Ptr::null(),
            closed: false,
            unpacked_blobs: VectorU8Vector::new(),
            next_to_read_blob_index: 0,
        };
        this.vptr = Ptr::new(rt::table!(SIMPLE_BLOB_FILE_READER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SimpleBlobFileReaderVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_BLOB_FILE_READER_VTABLE));
        if !self.file.is_null() && !self.closed {
            // Virtual resolution is off in dtors, so use a specific close().
            fuzztest_check_ok!(self, c"SimpleBlobFileReader::Close() is OK", 72);
        }
        self.unpacked_blobs.destroy_2();
        BlobFileReader::destroy(self);
    }

    #[inline]
    pub unsafe fn open(&self, ret: Ptr<Status>, path: string_view) {
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    77,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if !self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"already open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    78,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        rt::object!(StatusOr<Ptr<RemoteFile>>, mut value_or = remote_file_open(path, c"r".p()));
        if !value_or.ok() {
            value_or.status_move(ret);
            return;
        }
        self.m().file = *value_or.p().cast::<OperatorBase<Ptr<RemoteFile>>>().value();
        if self.file.is_null() {
            unknown_error(
                ret,
                string_view::of(c"can't open file"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    80,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        // Read the entire file at once.
        // It may be useful to read the file in chunks, but if we are going
        // to migrate to something else, it's not important here.
        rt::scoped!(vector<u8, allocator<u8>>, raw_bytes = vector::<u8, allocator<u8>>::new());
        {
            remote_file_read(ret, self.file, raw_bytes.p());
            let _status_value = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_status_value);
                return;
            }
        }
        {
            // close the file here, we won't need it.
            remote_file_close(ret, self.file);
            let _status_value = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_status_value);
                return;
            }
        }
        unpack_bytes_from_append_file(raw_bytes.p(), self.unpacked_blobs.p(), Ptr::null());
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(&self, ret: Ptr<Status>, blob: Ptr<Span<u8>>) {
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    93,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"was not open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    94,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if self.next_to_read_blob_index == self.unpacked_blobs.size() {
            out_of_range_error(
                ret,
                string_view::of(c"no more blobs"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    96,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        // Clear the previous blob to save RAM.
        if self.next_to_read_blob_index != 0 {
            self.unpacked_blobs.index_mut(self.next_to_read_blob_index.wrapping_sub(1)).clear();
        }
        *blob.m() = Span::from_vector(self.unpacked_blobs.index_mut(self.next_to_read_blob_index));
        self.m().next_to_read_blob_index = self.next_to_read_blob_index.wrapping_add(1);
        ok_status(ret);
    }

    /// Closes the file (it must be open).
    #[inline]
    pub unsafe fn close(&self, ret: Ptr<Status>) {
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    106,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"was not open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    107,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        self.m().closed = true;
        // Nothing to do here, we've already closed the underlying file (in open()).
        ok_status(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileReaderVtable {
    pub destroy: unsafe fn(*mut SimpleBlobFileReader),
    pub delete: unsafe fn(*mut SimpleBlobFileReader),
    pub open: unsafe fn(*mut Status, *mut SimpleBlobFileReader, string_view),
    pub read: unsafe fn(*mut Status, *mut SimpleBlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut SimpleBlobFileReader),
}

pub static SIMPLE_BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileReaderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimpleBlobFileReaderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            open: |p0, p1, p2| unsafe { (*p1).open(Ptr::new(p0), p2) },
            read: |p0, p1, p2| unsafe { (*p1).read(Ptr::new(p0), Ptr::new(p2)) },
            close: |p0, p1| unsafe { (*p1).close(Ptr::new(p0)) },
        },
    },));

/// See SimpleBlobFileReader.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileWriter {
    pub base: BlobFileWriter,
    pub file: Ptr<RemoteFile>,
    pub closed: bool,
}

rt::derives!(SimpleBlobFileWriter, base: BlobFileWriter);

impl SimpleBlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: BlobFileWriter::new(), file: Ptr::null(), closed: false };
        this.vptr = Ptr::new(rt::table!(SIMPLE_BLOB_FILE_WRITER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SimpleBlobFileWriterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_BLOB_FILE_WRITER_VTABLE));
        if !self.file.is_null() && !self.closed {
            // Virtual resolution is off in dtors, so use a specific close().
            fuzztest_check_ok!(self, c"SimpleBlobFileWriter::Close() is OK", 126);
        }
        BlobFileWriter::destroy(self);
    }

    #[inline]
    pub unsafe fn open(&self, ret: Ptr<Status>, path: string_view, mode: string_view) {
        if !(eq(mode, string_view::of(c"w")) || eq(mode, string_view::of(c"a"))) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                131,
                c"mode == \"w\" || mode == \"a\"".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                (*shl_string_view(
                    t.live().internal_stream().shl_i8::<7>(Ptr::new(rt::literal(b"mode: \0"))).raw(),
                    rt::same_bytes(mode),
                ))
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0"))),
            );
        }
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    132,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if !self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"already open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    133,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        rt::object!(StatusOr<Ptr<RemoteFile>>, mut value_or = remote_file_open(path, mode.data()));
        if !value_or.ok() {
            value_or.status_move(ret);
            return;
        }
        self.m().file = *value_or.p().cast::<OperatorBase<Ptr<RemoteFile>>>().value();
        if self.file.is_null() {
            unknown_error(
                ret,
                string_view::of(c"can't open file"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    135,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        {
            remote_file_set_write_buffer_size(ret, self.file, Self::MAX_BUFFERED_BYTES);
            let _status_value = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_status_value);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn write(&self, ret: Ptr<Status>, blob: Span<u8>) {
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    141,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"was not open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    142,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        rt::object!(vector<u8, allocator<u8>>, packed = pack_bytes_for_append_file(blob));
        {
            remote_file_append(ret, self.file, Span::from_vector(packed));
            let _status_value = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_status_value);
                return;
            }
        }
        {
            remote_file_flush(ret, self.file);
            let _status_value = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_status_value);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn close(&self, ret: Ptr<Status>) {
        if self.closed {
            failed_precondition_error(
                ret,
                string_view::of(c"already closed"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    150,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        if self.file.is_null() {
            failed_precondition_error(
                ret,
                string_view::of(c"was not open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    151,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
            return;
        }
        self.m().closed = true;
        {
            remote_file_close(ret, self.file);
            let _status_value = rt::guard(ret);
            if !ret.ok() {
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
    pub open: unsafe fn(*mut Status, *mut SimpleBlobFileWriter, string_view, string_view),
    pub write: unsafe fn(*mut Status, *mut SimpleBlobFileWriter, Span<u8>),
    pub close: unsafe fn(*mut Status, *mut SimpleBlobFileWriter),
}

pub static SIMPLE_BLOB_FILE_WRITER_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimpleBlobFileWriterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            open: |p0, p1, p2, p3| unsafe { (*p1).open(Ptr::new(p0), p2, p3) },
            write: |p0, p1, p2| unsafe { (*p1).write(Ptr::new(p0), p2) },
            close: |p0, p1| unsafe { (*p1).close(Ptr::new(p0)) },
        },
    },));

/// Implementation of `BlobFileReader` that can read files written in legacy or
/// Riegeli (https://github.com/google/riegeli) format.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReader {
    pub base: BlobFileReader,
    pub legacy_reader: unique_ptr<SimpleBlobFileReader, default_delete<SimpleBlobFileReader>>,
}

rt::derives!(DefaultBlobFileReader, base: BlobFileReader);

impl DefaultBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: BlobFileReader::new(), legacy_reader: unique_ptr::from_ptrrtcvoid(Ptr::null()) };
        this.vptr = Ptr::new(rt::table!(DEFAULT_BLOB_FILE_READER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DefaultBlobFileReaderVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_BLOB_FILE_READER_VTABLE));
        // Virtual resolution is off in dtors, so use a specific close().
        fuzztest_check_ok!(self, c"DefaultBlobFileReader::Close() is OK", 171);
        self.legacy_reader.destroy::<(), (), (), ()>();
        BlobFileReader::destroy(self);
    }

    #[inline]
    pub unsafe fn open(&self, ret: Ptr<Status>, path: string_view) {
        {
            self.close(ret);
            let _s = rt::guard(ret);
            if !ret.ok() {
                core::mem::forget(_s);
                return;
            }
        }
        // Because we fall back to a legacy reader, we can't distinguish between
        // an empty blob file and a file that is not a blob file. Once this behavior
        // changes (e.g., we get rid of the legacy reader), consider b/349115475 and
        // track down places that would benefit from this distinction.
        self.legacy_reader.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<SimpleBlobFileReader, default_delete<SimpleBlobFileReader>>>(
                SimpleBlobFileReader::new(),
            ))
            .0,
        ));
        {
            self.legacy_reader.open(ret, path);
            let _s = rt::guard(ret);
            if !ret.ok() {
                self.legacy_reader.assign_ptrrtcvoid(Ptr::null());
                core::mem::forget(_s);
                return;
            }
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn read(&self, ret: Ptr<Status>, blob: Ptr<Span<u8>>) {
        if self.legacy_reader.to_bool() {
            self.legacy_reader.read(ret, blob);
        } else {
            failed_precondition_error(
                ret,
                string_view::of(c"no reader open"),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    210,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".p(),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn close(&self, ret: Ptr<Status>) {
        self.legacy_reader.assign_ptrrtcvoid(Ptr::null());
        ok_status(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReaderVtable {
    pub destroy: unsafe fn(*mut DefaultBlobFileReader),
    pub delete: unsafe fn(*mut DefaultBlobFileReader),
    pub open: unsafe fn(*mut Status, *mut DefaultBlobFileReader, string_view),
    pub read: unsafe fn(*mut Status, *mut DefaultBlobFileReader, *mut Span<u8>),
    pub close: unsafe fn(*mut Status, *mut DefaultBlobFileReader),
}

pub static DEFAULT_BLOB_FILE_READER_VTABLE: rt::Const<(rt::VTable<DefaultBlobFileReaderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultBlobFileReaderVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            open: |p0, p1, p2| unsafe { (*p1).open(Ptr::new(p0), p2) },
            read: |p0, p1, p2| unsafe { (*p1).read(Ptr::new(p0), Ptr::new(p2)) },
            close: |p0, p1| unsafe { (*p1).close(Ptr::new(p0)) },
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
pub unsafe fn pack_bytes_for_append_file(ret: Ptr<vector<u8, allocator<u8>>>, blob: Span<u8>) {
    *ret.m() = vector::new();
    let _res = rt::guard(ret);
    rt::object!(string, hash = hash::hash(blob));
    loop {
        let absl_log_internal_check_op_result =
            check_eq_impl_usize(Ptr::to(&mut hash.size()), Ptr::to(&mut HASH_LEN), c"hash.size() == kHashLen".p());
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        rt::temp!(t, LogMessageFatal);
        construct_with_file_and_failure_msg(
            t.p().raw(),
            c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
            450,
            absl_log_internal_check_op_result.raw(),
        );
        rt::zeroed!(Voidify).and(t.live().internal_stream());
    }
    let size = blob.size();
    rt::local!(size_bytes, [u8; size_of::<usize>()]);
    size_bytes.cast::<usize>().write_unaligned(size);
    ret.insert_copy_with_last_str(
        __wrap_iter::from_ptr(ret.end_mut()),
        begin::<u8, 12>(PACK_BEG_MAGIC.p()),
        begin::<u8, 12>(PACK_BEG_MAGIC.p()).add(MAGIC_LEN),
    );
    ret.insert_copy_with_last_wrap_iter_wrap_iter_str(
        __wrap_iter::from_ptr(ret.end_mut()),
        hash.begin_mut(),
        hash.end_mut(),
    );
    ret.insert_copy_with_last_str(__wrap_iter::from_ptr(ret.end_mut()), begin(size_bytes), end(size_bytes));
    ret.insert_copy_with_last_str(__wrap_iter::from_ptr(ret.end_mut()), blob.begin(), blob.end());
    ret.insert_copy_with_last_str(
        __wrap_iter::from_ptr(ret.end_mut()),
        begin::<u8, 12>(PACK_END_MAGIC.p()),
        begin::<u8, 12>(PACK_END_MAGIC.p()).add(MAGIC_LEN),
    );
    core::mem::forget(_res);
}

/// Unpacks `packed_data` into `unpacked` and `hashes`.
/// `packed_data` is multiple data packed by pack_bytes_for_append_file()
/// and merged together.
/// `unpacked` or `hashes` can be nullptr.
/// Reverse to a sequence of pack_bytes_for_append_file() appended to each other.
pub unsafe fn unpack_bytes_from_append_file(
    packed_data: Ptr<vector<u8, allocator<u8>>>,
    unpacked: Ptr<VectorU8Vector>,
    hashes: Ptr<vector<string, allocator<string>>>,
) {
    let mut pos = packed_data.cbegin();
    loop {
        pos = search(pos, packed_data.end(), PACK_BEG_MAGIC.p()[0].p(), PACK_BEG_MAGIC.p()[MAGIC_LEN].p());
        if eq_wrap_iter(pos, packed_data.end()) {
            return;
        }
        pos.add_assign(MAGIC_LEN as isize);
        if (sub_wrap_iter(packed_data.end(), pos) as usize) < HASH_LEN {
            return;
        }
        rt::scoped!(string, hash = string::with_first(pos, pos.add(HASH_LEN as isize), rt::zeroed!(allocator<i8>)));
        pos.add_assign(HASH_LEN as isize);
        if (sub_wrap_iter(packed_data.end(), pos) as usize) < size_of::<usize>() {
            return;
        }
        let size: usize = pos.deref().cast::<usize>().read_unaligned();
        pos.add_assign(size_of::<usize>() as isize);
        if (sub_wrap_iter(packed_data.end(), pos) as usize) < size {
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, ba = vector::with_first_first_wrap_iter(pos, pos.add(size as isize)));
        pos.add_assign(size as isize);
        if (sub_wrap_iter(packed_data.end(), pos) as usize) < MAGIC_LEN {
            return;
        }
        if rt::memcmp(pos.deref().cast::<rt::c_void>(), PACK_END_MAGIC.p().cast::<rt::c_void>(), MAGIC_LEN) != 0 {
            continue;
        }
        pos.add_assign(MAGIC_LEN as isize);
        if {
            rt::object!(string, t = hash::hash(Span::from_vector(ba.p())));
            !crate::lib::string::eq(hash.p(), t)
        } {
            continue;
        }
        if !unpacked.is_null() {
            unpacked.push_back(ba.p());
        }
        if !hashes.is_null() {
            hashes.push_back(hash.p());
        }
    }
}

/// Creates a new object of a default implementation of BlobFileReader.
/// The current default implementation supports reading files in the bespoke
/// legacy or Riegeli (https://github.com/google/riegeli) format.
pub unsafe fn default_blob_file_reader_factory() -> unique_ptr<BlobFileReader, default_delete<BlobFileReader>> {
    unique_ptr::<BlobFileReader, default_delete<BlobFileReader>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique::<_, unique_ptr<DefaultBlobFileReader, default_delete<DefaultBlobFileReader>>>(
            DefaultBlobFileReader::new(),
        ))
        .0,
    ))
}

/// Creates a new object of a default implementation of BlobFileWriter.
/// If `riegeli` is `true`, the implementation uses Riegeli
/// (https://github.com/google/riegeli).
pub unsafe fn default_blob_file_writer_factory(
    riegeli: bool,
) -> unique_ptr<BlobFileWriter, default_delete<BlobFileWriter>> {
    // CENTIPEDE_DISABLE_RIEGELI
    if riegeli {
        rt::temp!(t, LogMessageFatal);
        construct_with_file(t.p().raw(), c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(), 500);
        rt::zeroed!(Voidify).and(
            t.live()
                .internal_stream()
                .shl_i8::<60>(Ptr::new(rt::literal(b"Riegeli unavailable: built with --use_riegeli set to false.\0"))),
        );
    } else {
        return unique_ptr::<BlobFileWriter, default_delete<BlobFileWriter>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<SimpleBlobFileWriter, default_delete<SimpleBlobFileWriter>>>(
                SimpleBlobFileWriter::new(),
            ))
            .0,
        ));
    }
    rt::unreachable()
}

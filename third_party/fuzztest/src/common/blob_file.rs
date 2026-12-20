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

use crate::imports::{ctor_i8_ptr_i32, ctor_i8_ptr_i32_i8_ptr, op_shl_string_view};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::third_party::abseil_cpp::absl::base::casts::implicit_cast_const_i8_ptr;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::{
    AsStatus, Check_EQImpl_usize_usize, GetReferenceableValue_usize,
};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_u8_ptr, op_eq___wrap_iter_const_u8_ptr_ref, op_sub_const_u8_ptr,
};
use crate::src::copies::lib::__vector::vector::{vector_u8, vector_vector_u8};
use crate::test_::unittests::copies::lib::__algorithm::search::search_295e;
use crate::test_::unittests::copies::lib::__iterator::access::{begin_const_u8_12, begin_u8_8, end_u8_8};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_DefaultBlobFileReader_0, make_unique_SimpleBlobFileReader_0, make_unique_SimpleBlobFileWriter_0,
    unique_ptr_BlobFileReader, unique_ptr_BlobFileWriter, unique_ptr_SimpleBlobFileReader,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_const_Status_ptr_const_i8_ptr;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_u8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase_RemoteFile_ptr;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_RemoteFile_ptr;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::MakeCheckFailString;
use crate::third_party::abseil_cpp::absl::status::status::{
    FailedPreconditionError, OkStatus, OutOfRangeError, Status, UnknownError,
};
use crate::third_party::fuzztest::src::common::hash::{Hash_Span_const_u8, kHashLen};
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::{
    RemoteFileAppend, RemoteFileClose, RemoteFileFlush, RemoteFileOpen, RemoteFileRead, RemoteFileSetWriteBufferSize,
};

pub const kMagicLen: usize = 11;

pub static kPackBegMagic: rt::Const<[u8; 12]> = rt::Const::new([45, 67, 101, 110, 116, 105, 112, 101, 100, 101, 45, 0]);

pub static kPackEndMagic: rt::Const<[u8; 12]> = rt::Const::new([45, 101, 100, 101, 112, 105, 116, 110, 101, 67, 45, 0]);

// Simple implementations of `BlobFileReader` / `BlobFileWriter` based on
// `PackBytesForAppendFile()` / `UnpackBytesFromAppendFile()`.
// We expect to eventually replace this code with something more robust,
// and efficient, e.g. possibly https://github.com/google/riegeli.
// But the current implementation is fully functional.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileReader {
    pub base: BlobFileReader,
    pub file_: *mut RemoteFile,
    pub closed_: bool,
    pub unpacked_blobs_: vector_vector_u8,
    pub next_to_read_blob_index_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileReader_vtable {
    pub destroy: unsafe fn(*mut SimpleBlobFileReader),
    pub delete: unsafe fn(*mut SimpleBlobFileReader),
    pub Open: unsafe fn(*mut Status, *mut SimpleBlobFileReader, string_view),
    pub Read: unsafe fn(*mut Status, *mut SimpleBlobFileReader, *mut Span_const_u8),
    pub Close: unsafe fn(*mut Status, *mut SimpleBlobFileReader),
}

pub static SimpleBlobFileReader_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileReader_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleBlobFileReader_vtable {
            destroy: SimpleBlobFileReader::dtor,
            delete: |p0| unsafe {
                SimpleBlobFileReader::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Open: SimpleBlobFileReader::Open,
            Read: SimpleBlobFileReader::Read,
            Close: SimpleBlobFileReader::Close,
        },
    },));

impl SimpleBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: BlobFileReader::new(),
            file_: std::ptr::null_mut::<RemoteFile>(),
            closed_: false,
            unpacked_blobs_: vector_vector_u8::new(),
            next_to_read_blob_index_: 0,
        };
        this.base.vptr = &raw const SimpleBlobFileReader_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SimpleBlobFileReader_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file_.is_null() && !(*this).closed_ {
            let mut absl_log_internal_check_ok_goo = pair_const_Status_ptr_const_i8_ptr::new_a955();
            while {
                rt::temp!(t_1, Status);
                Self::Close(t_1.p(), this);
                absl_log_internal_check_ok_goo.first = AsStatus(t_1.live());
                absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                    rt::EMPTY.as_ptr()
                } else {
                    MakeCheckFailString(
                        absl_log_internal_check_ok_goo.first,
                        c"SimpleBlobFileReader::Close() is OK".as_ptr(),
                    )
                };
                !Status::ok(absl_log_internal_check_ok_goo.first)
            } {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                        72,
                        absl_log_internal_check_ok_goo.second,
                    );
                    rt::zeroed!(Voidify)
                        .op_land_LogMessage_ref(LogMessage::InternalStream(t_2.live() as *mut LogMessage));
                }
            }
        }
        vector_vector_u8::dtor(&raw mut (*this).unpacked_blobs_);
        BlobFileReader::dtor(this as *mut BlobFileReader);
    }

    #[inline]
    pub unsafe fn Open(ret: *mut Status, this: *mut Self, path: string_view) {
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    77,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if !(*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    78,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        let mut value_or_79 = rt::room!(StatusOr_RemoteFile_ptr);
        RemoteFileOpen(&raw mut value_or_79, path, c"r".as_ptr());
        let _value_or_79 = rt::guard(&raw mut value_or_79);
        if !StatusOr_RemoteFile_ptr::ok(&raw const value_or_79) {
            StatusOr_RemoteFile_ptr::status(ret, &raw mut value_or_79);
            return;
        }
        (*this).file_ = *OperatorBase_RemoteFile_ptr::value(&raw mut value_or_79 as *mut OperatorBase_RemoteFile_ptr);
        if (*this).file_.is_null() {
            UnknownError(
                ret,
                string_view { __data_: c"can't open file".as_ptr(), __size_: 15 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    80,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        // Read the entire file at once.
        // It may be useful to read the file in chunks, but if we are going
        // to migrate to something else, it's not important here.
        let mut raw_bytes = vector_u8::new();
        let _raw_bytes = rt::guard(&raw mut raw_bytes);
        {
            RemoteFileRead(ret, (*this).file_, &raw mut raw_bytes);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value.forget();
                return;
            }
        }
        {
            RemoteFileClose(ret, (*this).file_);
            let _status_value_2 = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value_2.forget();
                return;
            }
        }
        UnpackBytesFromAppendFile(
            &raw const raw_bytes,
            &raw mut (*this).unpacked_blobs_,
            std::ptr::null_mut::<vector_string>(),
        );
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Read(ret: *mut Status, this: *mut Self, blob: *mut Span_const_u8) {
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    93,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"was not open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    94,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).next_to_read_blob_index_ == vector_vector_u8::size(&raw const (*this).unpacked_blobs_) {
            OutOfRangeError(
                ret,
                string_view { __data_: c"no more blobs".as_ptr(), __size_: 13 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    96,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).next_to_read_blob_index_ != 0 {
            vector_u8::clear(vector_vector_u8::op_index(
                &raw mut (*this).unpacked_blobs_,
                (*this).next_to_read_blob_index_.wrapping_sub(1),
            ));
        }
        *blob = Span_const_u8::new_vector_u8_void_vector_u8_i32(vector_vector_u8::op_index(
            &raw mut (*this).unpacked_blobs_,
            (*this).next_to_read_blob_index_,
        ));
        (*this).next_to_read_blob_index_ = (*this).next_to_read_blob_index_.wrapping_add(1);
        OkStatus(ret);
    }

    // Closes the file (it must be open).
    #[inline]
    pub unsafe fn Close(ret: *mut Status, this: *mut Self) {
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    106,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"was not open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    107,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        (*this).closed_ = true;
        // Nothing to do here, we've already closed the underlying file (in Open()).
        OkStatus(ret);
    }
}

// See SimpleBlobFileReader.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileWriter {
    pub base: BlobFileWriter,
    pub file_: *mut RemoteFile,
    pub closed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleBlobFileWriter_vtable {
    pub destroy: unsafe fn(*mut SimpleBlobFileWriter),
    pub delete: unsafe fn(*mut SimpleBlobFileWriter),
    pub Open: unsafe fn(*mut Status, *mut SimpleBlobFileWriter, string_view, string_view),
    pub Write: unsafe fn(*mut Status, *mut SimpleBlobFileWriter, Span_const_u8),
    pub Close: unsafe fn(*mut Status, *mut SimpleBlobFileWriter),
}

pub static SimpleBlobFileWriter_VTABLE: rt::Const<(rt::VTable<SimpleBlobFileWriter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimpleBlobFileWriter_vtable {
            destroy: SimpleBlobFileWriter::dtor,
            delete: |p0| unsafe {
                SimpleBlobFileWriter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Open: SimpleBlobFileWriter::Open,
            Write: SimpleBlobFileWriter::Write,
            Close: SimpleBlobFileWriter::Close,
        },
    },));

impl SimpleBlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: BlobFileWriter::new(), file_: std::ptr::null_mut::<RemoteFile>(), closed_: false };
        this.base.vptr = &raw const SimpleBlobFileWriter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SimpleBlobFileWriter_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).file_.is_null() && !(*this).closed_ {
            let mut absl_log_internal_check_ok_goo = pair_const_Status_ptr_const_i8_ptr::new_a955();
            while {
                rt::temp!(t_1, Status);
                Self::Close(t_1.p(), this);
                absl_log_internal_check_ok_goo.first = AsStatus(t_1.live());
                absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                    rt::EMPTY.as_ptr()
                } else {
                    MakeCheckFailString(
                        absl_log_internal_check_ok_goo.first,
                        c"SimpleBlobFileWriter::Close() is OK".as_ptr(),
                    )
                };
                !Status::ok(absl_log_internal_check_ok_goo.first)
            } {
                {
                    rt::temp!(t_2, LogMessageFatal);
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                        126,
                        absl_log_internal_check_ok_goo.second,
                    );
                    rt::zeroed!(Voidify)
                        .op_land_LogMessage_ref(LogMessage::InternalStream(t_2.live() as *mut LogMessage));
                }
            }
        }
        BlobFileWriter::dtor(this as *mut BlobFileWriter);
    }

    #[inline]
    pub unsafe fn Open(ret: *mut Status, this: *mut Self, path: string_view, mode: string_view) {
        {
            rt::temp!(t_1, LogMessageFatal);
            if !(op_eq_i8_char_traits_i8_1(mode, string_view { __data_: c"w".as_ptr(), __size_: 1 })
                || op_eq_i8_char_traits_i8_1(mode, string_view { __data_: c"a".as_ptr(), __size_: 1 }))
            {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                    131,
                    c"mode == \"w\" || mode == \"a\"".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_2(
                    op_shl_string_view(
                        LogMessage::op_shl_7(
                            LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                            c"mode: ".as_ptr() as *const [i8; 7],
                        ),
                        mode,
                    ),
                    c" ".as_ptr() as *const [i8; 2],
                ));
            }
        }
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    132,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if !(*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    133,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        let mut value_or_134 = rt::room!(StatusOr_RemoteFile_ptr);
        RemoteFileOpen(&raw mut value_or_134, path, mode.__Cr_data_const_6cc5d());
        let _value_or_134 = rt::guard(&raw mut value_or_134);
        if !StatusOr_RemoteFile_ptr::ok(&raw const value_or_134) {
            StatusOr_RemoteFile_ptr::status(ret, &raw mut value_or_134);
            return;
        }
        (*this).file_ = *OperatorBase_RemoteFile_ptr::value(&raw mut value_or_134 as *mut OperatorBase_RemoteFile_ptr);
        if (*this).file_.is_null() {
            UnknownError(
                ret,
                string_view { __data_: c"can't open file".as_ptr(), __size_: 15 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    135,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        {
            RemoteFileSetWriteBufferSize(ret, (*this).file_, Self::kMaxBufferedBytes);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value.forget();
                return;
            }
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Write(ret: *mut Status, this: *mut Self, blob: Span_const_u8) {
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    141,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"was not open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    142,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        let mut packed = rt::room!(vector_u8);
        PackBytesForAppendFile(&raw mut packed, blob);
        let _packed = rt::guard(&raw mut packed);
        {
            RemoteFileAppend(ret, (*this).file_, Span_const_u8::new_vector_u8_void_vector_u8_i32(&raw const packed));
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value.forget();
                return;
            }
        }
        {
            RemoteFileFlush(ret, (*this).file_);
            let _status_value_2 = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value_2.forget();
                return;
            }
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Close(ret: *mut Status, this: *mut Self) {
        if (*this).closed_ {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"already closed".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    150,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        if (*this).file_.is_null() {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"was not open".as_ptr(), __size_: 12 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    151,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
            return;
        }
        (*this).closed_ = true;
        {
            RemoteFileClose(ret, (*this).file_);
            let _status_value = rt::guard(ret);
            if !Status::ok(ret) {
                _status_value.forget();
                return;
            }
        }
        OkStatus(ret);
    }

    pub const kMB: usize = 1024 * 1024;

    pub const kMaxBufferedBytes: usize = 100 * Self::kMB;
}

// Implementation of `BlobFileReader` that can read files written in legacy or
// Riegeli (https://github.com/google/riegeli) format.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReader {
    pub base: BlobFileReader,
    pub legacy_reader_: unique_ptr_SimpleBlobFileReader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultBlobFileReader_vtable {
    pub destroy: unsafe fn(*mut DefaultBlobFileReader),
    pub delete: unsafe fn(*mut DefaultBlobFileReader),
    pub Open: unsafe fn(*mut Status, *mut DefaultBlobFileReader, string_view),
    pub Read: unsafe fn(*mut Status, *mut DefaultBlobFileReader, *mut Span_const_u8),
    pub Close: unsafe fn(*mut Status, *mut DefaultBlobFileReader),
}

pub static DefaultBlobFileReader_VTABLE: rt::Const<(rt::VTable<DefaultBlobFileReader_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultBlobFileReader_vtable {
            destroy: DefaultBlobFileReader::dtor,
            delete: |p0| unsafe {
                DefaultBlobFileReader::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Open: DefaultBlobFileReader::Open,
            Read: DefaultBlobFileReader::Read,
            Close: DefaultBlobFileReader::Close,
        },
    },));

impl DefaultBlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: BlobFileReader::new(),
            legacy_reader_: unique_ptr_SimpleBlobFileReader::new_27e1(std::ptr::null_mut::<rt::c_void>()),
        };
        this.base.vptr = &raw const DefaultBlobFileReader_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultBlobFileReader_VTABLE.0.0.slots as *const rt::Table;
        let mut absl_log_internal_check_ok_goo = pair_const_Status_ptr_const_i8_ptr::new_a955();
        while {
            rt::temp!(t_1, Status);
            Self::Close(t_1.p(), this);
            absl_log_internal_check_ok_goo.first = AsStatus(t_1.live());
            absl_log_internal_check_ok_goo.second = if Status::ok(absl_log_internal_check_ok_goo.first) {
                rt::EMPTY.as_ptr()
            } else {
                MakeCheckFailString(
                    absl_log_internal_check_ok_goo.first,
                    c"DefaultBlobFileReader::Close() is OK".as_ptr(),
                )
            };
            !Status::ok(absl_log_internal_check_ok_goo.first)
        } {
            {
                rt::temp!(t_2, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                    171,
                    absl_log_internal_check_ok_goo.second,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_2.live() as *mut LogMessage));
            }
        }
        unique_ptr_SimpleBlobFileReader::dtor(&raw mut (*this).legacy_reader_);
        BlobFileReader::dtor(this as *mut BlobFileReader);
    }

    #[inline]
    pub unsafe fn Open(ret: *mut Status, this: *mut Self, path: string_view) {
        {
            Self::Close(ret, this);
            let _s = rt::guard(ret);
            if !Status::ok(ret) {
                _s.forget();
                return;
            }
        }
        // Because we fall back to a legacy reader, we can't distinguish between
        // an empty blob file and a file that is not a blob file. Once this behavior
        // changes (e.g., we get rid of the legacy reader), consider b/349115475 and
        // track down places that would benefit from this distinction.
        unique_ptr_SimpleBlobFileReader::op_assign_unique_ptr_SimpleBlobFileReader_ref(
            &raw mut (*this).legacy_reader_,
            &mut rt::scoped(make_unique_SimpleBlobFileReader_0()).0,
        );
        {
            let this_1 = (*this).legacy_reader_.op_arrow();
            SimpleBlobFileReader::Open(ret, this_1, path);
            let _s_2 = rt::guard(ret);
            if !Status::ok(ret) {
                unique_ptr_SimpleBlobFileReader::op_assign(
                    &raw mut (*this).legacy_reader_,
                    std::ptr::null_mut::<rt::c_void>(),
                );
                _s_2.forget();
                return;
            }
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn Read(ret: *mut Status, this: *mut Self, blob: *mut Span_const_u8) {
        if (*this).legacy_reader_.to_bool() {
            let this_1 = (*this).legacy_reader_.op_arrow();
            SimpleBlobFileReader::Read(ret, this_1, blob);
        } else {
            FailedPreconditionError(
                ret,
                string_view { __data_: c"no reader open".as_ptr(), __size_: 14 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    210,
                    c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn Close(ret: *mut Status, this: *mut Self) {
        unique_ptr_SimpleBlobFileReader::op_assign(&raw mut (*this).legacy_reader_, std::ptr::null_mut::<rt::c_void>());
        OkStatus(ret);
    }
}

// Pack 'data' such that it can be appended to a file and later extracted:
//   * kPackBegMagic
//   * hash(data)
//   * data.size() (8 bytes)
//   * data itself
//   * kPackEndMagic
// Storing the magics and the hash is a precaution against partial writes.
// UnpackBytesFromAppendFile looks for the kPackBegMagic and so
// it will ignore any partially-written data.
//
// This is simple and efficient, but I wonder if there is a ready-to-use
// standard open-source alternative. Or should we just use tar?
pub unsafe fn PackBytesForAppendFile(ret: *mut vector_u8, blob: Span_const_u8) {
    *ret = vector_u8::new();
    let _res = rt::guard(ret);
    let mut hash = rt::room!(string);
    Hash_Span_const_u8(&raw mut hash, blob);
    let _hash = rt::guard(&raw mut hash);
    loop {
        let absl_log_internal_check_op_result = Check_EQImpl_usize_usize(
            &GetReferenceableValue_usize(string::size(&raw const hash)),
            &GetReferenceableValue_usize(kHashLen),
            c"hash.size() == kHashLen".as_ptr(),
        );
        if absl_log_internal_check_op_result.is_null() {
            break;
        }
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(),
                450,
                implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
        }
    }
    let size: usize = blob.size();
    rt::large!(size_bytes, [u8; 8]);
    (size_bytes as *mut usize).write_unaligned(size);
    vector_u8::insert_const_u8_ptr_0(
        ret,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
        begin_const_u8_12(kPackBegMagic.p()),
        begin_const_u8_12(kPackBegMagic.p()).add(kMagicLen),
    );
    vector_u8::insert___wrap_iter_i8_ptr_0(
        ret,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
        string::begin(&raw mut hash),
        string::end(&raw mut hash),
    );
    vector_u8::insert_u8_ptr_0(
        ret,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
        begin_u8_8(size_bytes),
        end_u8_8(size_bytes),
    );
    vector_u8::insert_const_u8_ptr_0(
        ret,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
        blob.begin(),
        blob.end(),
    );
    vector_u8::insert_const_u8_ptr_0(
        ret,
        __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
        begin_const_u8_12(kPackEndMagic.p()),
        begin_const_u8_12(kPackEndMagic.p()).add(kMagicLen),
    );
    _res.forget();
}

// Reverse to a sequence of PackBytesForAppendFile() appended to each other.
pub unsafe fn UnpackBytesFromAppendFile(
    packed_data: *const vector_u8,
    unpacked: *mut vector_vector_u8,
    hashes: *mut vector_string,
) {
    let mut pos = vector_u8::cbegin(packed_data);
    loop {
        pos = search_295e(
            pos,
            vector_u8::end_const(packed_data),
            &raw const (*kPackBegMagic.p())[0],
            &raw const (*kPackBegMagic.p())[11],
        );
        let a_2 = vector_u8::end_const(packed_data);
        if op_eq___wrap_iter_const_u8_ptr_ref(pos, a_2) {
            return;
        }
        __wrap_iter_const_u8_ptr::op_add_assign(&raw mut pos, kMagicLen as isize);
        if (op_sub_const_u8_ptr(vector_u8::end_const(packed_data), pos) as usize) < kHashLen {
            return;
        }
        let mut hash = rt::room!(string);
        string::ctor___wrap_iter_const_u8_ptr_0(
            &raw mut hash,
            pos,
            pos.op_add(kHashLen as isize),
            rt::zeroed!(allocator_i8),
        );
        let _hash = rt::guard(&raw mut hash);
        __wrap_iter_const_u8_ptr::op_add_assign(&raw mut pos, kHashLen as isize);
        if (op_sub_const_u8_ptr(vector_u8::end_const(packed_data), pos) as usize) < size_of::<usize>() {
            return;
        }
        let size: usize = (pos.op_deref() as *const usize).read_unaligned();
        __wrap_iter_const_u8_ptr::op_add_assign(&raw mut pos, size_of::<usize>() as isize);
        if (op_sub_const_u8_ptr(vector_u8::end_const(packed_data), pos) as usize) < size {
            return;
        }
        let mut ba = rt::room!(vector_u8);
        vector_u8::ctor___wrap_iter_const_u8_ptr_0(&raw mut ba, pos, pos.op_add(size as isize));
        let _ba = rt::guard(&raw mut ba);
        __wrap_iter_const_u8_ptr::op_add_assign(&raw mut pos, size as isize);
        if (op_sub_const_u8_ptr(vector_u8::end_const(packed_data), pos) as usize) < kMagicLen {
            return;
        }
        if rt::memcmp(pos.op_deref() as *const rt::c_void, kPackEndMagic.p() as *const rt::c_void, kMagicLen) != 0 {
            continue;
        }
        __wrap_iter_const_u8_ptr::op_add_assign(&raw mut pos, kMagicLen as isize);
        if {
            rt::temp!(t_3, string);
            Hash_Span_const_u8(t_3.p(), Span_const_u8::new_vector_u8_void_vector_u8_i32(&raw const ba));
            !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const hash, t_3.live())
        } {
            continue;
        }
        if !unpacked.is_null() {
            vector_vector_u8::push_back(unpacked, &raw mut ba);
        }
        if !hashes.is_null() {
            vector_string::__Cr_push_back_string_ref_206d1(hashes, &raw mut hash);
        }
    }
}

pub unsafe fn DefaultBlobFileReaderFactory() -> unique_ptr_BlobFileReader {
    unique_ptr_BlobFileReader::new_a3d7(&mut rt::scoped(make_unique_DefaultBlobFileReader_0()).0)
}

pub unsafe fn DefaultBlobFileWriterFactory(riegeli: bool) -> unique_ptr_BlobFileWriter {
    if riegeli {
        {
            rt::temp!(t_1, LogMessageFatal);
            ctor_i8_ptr_i32(t_1.p(), c"../../third_party/fuzztest/src/common/blob_file.cc".as_ptr(), 500);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_60(
                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                c"Riegeli unavailable: built with --use_riegeli set to false.".as_ptr() as *const [i8; 60],
            ));
        }
    } else {
        return unique_ptr_BlobFileWriter::new_0a5c(&mut rt::scoped(make_unique_SimpleBlobFileWriter_0()).0);
    }
    rt::unreachable()
}

// Reads blobs from a BlobFile. See the top file comment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileReader_vtable {
    pub destroy: unsafe fn(*mut BlobFileReader),
    pub delete: unsafe fn(*mut BlobFileReader),
    pub Open: unsafe fn(*mut Status, *mut BlobFileReader, string_view),
    pub Read: unsafe fn(*mut Status, *mut BlobFileReader, *mut Span_const_u8),
    pub Close: unsafe fn(*mut Status, *mut BlobFileReader),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileReader {
    pub vptr: *const rt::Table,
}

pub static BlobFileReader_VTABLE: rt::Const<(rt::VTable<BlobFileReader_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BlobFileReader_vtable {
        destroy: BlobFileReader::dtor,
        delete: |p0| unsafe {
            BlobFileReader::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Open: |p0, p1, p2| rt::pure_virtual(),
        Read: |p0, p1, p2| rt::pure_virtual(),
        Close: |p0, p1| rt::pure_virtual(),
    },
},));

impl BlobFileReader {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BlobFileReader_VTABLE.0.0.slots as *const rt::Table } }

    // Implementations must take care to call their Close() in the dtor, unless
    // the client has already explicitly called it.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// Writes blobs to a BlobFile. See the top file comment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileWriter_vtable {
    pub destroy: unsafe fn(*mut BlobFileWriter),
    pub delete: unsafe fn(*mut BlobFileWriter),
    pub Open: unsafe fn(*mut Status, *mut BlobFileWriter, string_view, string_view),
    pub Write: unsafe fn(*mut Status, *mut BlobFileWriter, Span_const_u8),
    pub Close: unsafe fn(*mut Status, *mut BlobFileWriter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlobFileWriter {
    pub vptr: *const rt::Table,
}

pub static BlobFileWriter_VTABLE: rt::Const<(rt::VTable<BlobFileWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BlobFileWriter_vtable {
        destroy: BlobFileWriter::dtor,
        delete: |p0| unsafe {
            BlobFileWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Open: |p0, p1, p2, p3| rt::pure_virtual(),
        Write: |p0, p1, p2| rt::pure_virtual(),
        Close: |p0, p1| rt::pure_virtual(),
    },
},));

impl BlobFileWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BlobFileWriter_VTABLE.0.0.slots as *const rt::Table } }

    // Implementations must take care to call their Close() in the dtor, unless
    // the client has already explicitly called it.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

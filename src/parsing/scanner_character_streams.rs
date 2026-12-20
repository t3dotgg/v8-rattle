// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-character-streams.cc, src/parsing/scanner-character-streams.h

use crate::include::v8_primitive::{String_, String__ExternalStringResourceBase, String__ExternalStringResourceBase_vtable};
use crate::include::v8_script::{
    ScriptCompiler_ExternalSourceStream, ScriptCompiler_ExternalSourceStreamBase,
    ScriptCompiler_ExternalSourceStream_vtable, ScriptCompiler_FlexibleExternalSourceStream,
    ScriptCompiler_FlexibleExternalSourceStream_Chunk, ScriptCompiler_FlexibleExternalSourceStream_vtable,
    ScriptCompiler_StreamedSource, ScriptCompiler_StreamedSource_Encoding,
    script_compiler_flexible_external_source_stream_chunk_encoding,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::{
    __Cr_make_shared_vector_Chunk_0_684_3a78b, __Cr_make_shared_vector_Chunk_0_684_a175d,
    __Cr_make_shared_vector_Chunk_0_684_ee18f, __Cr_make_shared_vector_Chunk_0_684_f355f,
    __Cr_shared_ptr_vector_Chunk_02c54, __Cr_shared_ptr_vector_Chunk_573a1, __Cr_shared_ptr_vector_Chunk_58304,
    __Cr_shared_ptr_vector_Chunk_7aec7,
};
use crate::src::base::logging::{CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::iterator::{
    base_Reversed_vector_Chunk_vector_Chunk_ref_104_68112, base_Reversed_vector_Chunk_vector_Chunk_ref_104_b518b,
    base_Reversed_vector_Chunk_vector_Chunk_ref_104_bf8fa,
};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLEImpl_i32_u32};
use crate::src::copies::lib::__algorithm::transform::transform_const_u8_ptr_u16_ptr_Lambda;
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde, __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f,
    __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4, op_ne_89d7, op_ne_eefb, op_ne_f23d,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Utf16CharacterStream, unique_ptr_const_u16_array, unique_ptr_const_u8_array,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_String_, handle_String_};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::casting::{
    Cast_2259, Cast_5bac, Cast_SeqOneByteString_String__Handle, Cast_SeqTwoByteString_String__Handle,
    Cast_SlicedString_String__Tagged, Cast_ThinString_String__Tagged, Cast_a7d1, Cast_de33,
};
use crate::src::objects::heap_object::{
    IsExternalOneByteString_Tagged_HeapObject, IsExternalTwoByteString_Tagged_HeapObject,
    IsSeqOneByteString_Tagged_HeapObject, IsSeqTwoByteString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject,
    IsThinString_Tagged_HeapObject,
};
use crate::src::objects::string::{
    ExternalOneByteString, ExternalTwoByteString, SeqOneByteString, SeqTwoByteString, SlicedString, ThinString,
};
use crate::src::objects::tagged::{
    Tagged_ExternalOneByteString, Tagged_ExternalString, Tagged_ExternalTwoByteString, Tagged_String_,
};
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::NonAsciiStart;
use crate::src::utils::memcopy::internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9;
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoder_State};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExternalStringLock {
    // Not nullptr.
    pub resource_: *const String__ExternalStringResourceBase,
}

impl ScopedExternalStringLock {
    #[inline]
    pub unsafe fn new(string: Tagged_ExternalString) -> Self {
        let mut this = Self { resource_: std::ptr::null::<String__ExternalStringResourceBase>() };
        if IsExternalOneByteString_Tagged_HeapObject(string.base) {
            this.resource_ =
                ExternalOneByteString::resource(Cast_2259(string, SourceLocation::CurrentIfDebug()).op_arrow())
                    as *const String__ExternalStringResourceBase;
        } else {
            this.resource_ =
                ExternalTwoByteString::resource(Cast_de33(string, SourceLocation::CurrentIfDebug()).op_arrow())
                    as *const String__ExternalStringResourceBase;
        }
        ((**(this.resource_ as *const *const String__ExternalStringResourceBase_vtable)).Lock)(this.resource_);
        this
    }

    // Copying a lock increases the locking depth.
    #[inline]
    pub unsafe fn new_ScopedExternalStringLock_ref(other: *const Self) -> Self {
        let this = Self { resource_: (*other).resource_ };
        ((**(this.resource_ as *const *const String__ExternalStringResourceBase_vtable)).Lock)(this.resource_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ((**((*this).resource_ as *const *const String__ExternalStringResourceBase_vtable)).Unlock)((*this).resource_);
    }
}

pub const kUtf8Bom: u32 = 0xFEFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range_u8 {
    pub start: *const u8,
    pub end: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range_u16 {
    pub start: *const u16,
    pub end: *const u16,
}

impl Range_u8 {
    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize { rt::ptr_diff((*this).end, (*this).start) as usize }
}

impl Range_u16 {
    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize { rt::ptr_diff((*this).end, (*this).start) as usize }
}

// A Char stream backed by an on-heap SeqOneByteString or SeqTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapStream_u8 {
    pub string_: Handle_SeqOneByteString,
    pub start_offset_: usize,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapStream_u16 {
    pub string_: Handle_SeqTwoByteString,
    pub start_offset_: usize,
    pub length_: usize,
}

impl OnHeapStream_u8 {
    #[inline]
    pub unsafe fn new_Handle_SeqOneByteString(
        string: Handle_SeqOneByteString,
        start_offset: usize,
        end: usize,
    ) -> Self {
        Self { string_: string, start_offset_: start_offset, length_: end }
    }
}

impl OnHeapStream_u16 {
    #[inline]
    pub unsafe fn new_Handle_SeqTwoByteString(
        string: Handle_SeqTwoByteString,
        start_offset: usize,
        end: usize,
    ) -> Self {
        Self { string_: string, start_offset_: start_offset, length_: end }
    }
}

impl OnHeapStream_u8 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        let this = Self { string_: Handle_SeqOneByteString::new(), start_offset_: 0, length_: 0 };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl OnHeapStream_u16 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        let this = Self { string_: Handle_SeqTwoByteString::new(), start_offset_: 0, length_: 0 };
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl OnHeapStream_u8 {
    // The no_gc argument is only here because of the templated way this class
    // is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u8 {
        Range_u8 {
            start: SeqOneByteString::GetChars((*this).string_.op_arrow().op_arrow(), *no_gc)
                .add((*this).start_offset_.wrapping_add((*this).length_.min(pos))),
            end: SeqOneByteString::GetChars((*this).string_.op_arrow().op_arrow(), *no_gc)
                .add((*this).start_offset_.wrapping_add((*this).length_)),
        }
    }
}

impl OnHeapStream_u16 {
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u16 {
        Range_u16 {
            start: SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow(), *no_gc)
                .add((*this).start_offset_.wrapping_add((*this).length_.min(pos))),
            end: SeqTwoByteString::GetChars((*this).string_.op_arrow().op_arrow(), *no_gc)
                .add((*this).start_offset_.wrapping_add((*this).length_)),
        }
    }

    pub const kCanBeCloned: bool = false;
}

impl OnHeapStream_u8 {
    pub const kCanAccessHeap: bool = true;
}

impl OnHeapStream_u16 {
    pub const kCanAccessHeap: bool = true;
}

// A Char stream backed by an off-heap ExternalOneByteString or
// ExternalTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringStream_u8 {
    pub lock_: ScopedExternalStringLock,
    pub data_: *const u8,
    pub length_: usize,
}

impl ExternalStringStream_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScopedExternalStringLock::dtor(&raw mut (*this).lock_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringStream_u16 {
    pub lock_: ScopedExternalStringLock,
    pub data_: *const u16,
    pub length_: usize,
}

impl ExternalStringStream_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScopedExternalStringLock::dtor(&raw mut (*this).lock_); }
}

impl ExternalStringStream_u8 {
    #[inline]
    pub unsafe fn new_Tagged_ExternalOneByteString(
        string: Tagged_ExternalOneByteString,
        start_offset: usize,
        length: usize,
    ) -> Self {
        Self {
            lock_: ScopedExternalStringLock::new(Tagged_ExternalString::new_ExternalOneByteString(string)),
            data_: ExternalOneByteString::GetChars(string.op_arrow()).add(start_offset),
            length_: length,
        }
    }
}

impl ExternalStringStream_u16 {
    #[inline]
    pub unsafe fn new_Tagged_ExternalTwoByteString(
        string: Tagged_ExternalTwoByteString,
        start_offset: usize,
        length: usize,
    ) -> Self {
        Self {
            lock_: ScopedExternalStringLock::new(Tagged_ExternalString::new_ExternalTwoByteString(string)),
            data_: ExternalTwoByteString::GetChars(string.op_arrow()).add(start_offset),
            length_: length,
        }
    }
}

impl ExternalStringStream_u8 {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            lock_: ScopedExternalStringLock::new_ScopedExternalStringLock_ref(&raw const (*other).lock_),
            data_: (*other).data_,
            length_: (*other).length_,
        }
    }
}

impl ExternalStringStream_u16 {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            lock_: ScopedExternalStringLock::new_ScopedExternalStringLock_ref(&raw const (*other).lock_),
            data_: (*other).data_,
            length_: (*other).length_,
        }
    }
}

impl ExternalStringStream_u8 {
    // The no_gc argument is only here because of the templated way this class
    // is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u8 {
        Range_u8 { start: (*this).data_.add((*this).length_.min(pos)), end: (*this).data_.add((*this).length_) }
    }
}

impl ExternalStringStream_u16 {
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u16 {
        Range_u16 { start: (*this).data_.add((*this).length_.min(pos)), end: (*this).data_.add((*this).length_) }
    }

    pub const kCanBeCloned: bool = true;
}

impl ExternalStringStream_u8 {
    pub const kCanAccessHeap: bool = false;
}

impl ExternalStringStream_u16 {
    pub const kCanAccessHeap: bool = false;
}

// A Char stream backed by a C array. Testing only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingStream_u8 {
    pub data_: *const u8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingStream_u16 {
    pub data_: *const u16,
    pub length_: usize,
}

impl TestingStream_u8 {
    #[inline]
    pub unsafe fn new(data: *const u8, length: usize) -> Self { Self { data_: data, length_: length } }
}

impl TestingStream_u16 {
    #[inline]
    pub unsafe fn new(data: *const u16, length: usize) -> Self { Self { data_: data, length_: length } }
}

impl TestingStream_u8 {
    // The no_gc argument is only here because of the templated way this class
    // is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u8 {
        Range_u8 { start: (*this).data_.add((*this).length_.min(pos)), end: (*this).data_.add((*this).length_) }
    }
}

impl TestingStream_u16 {
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u16 {
        Range_u16 { start: (*this).data_.add((*this).length_.min(pos)), end: (*this).data_.add((*this).length_) }
    }

    pub const kCanBeCloned: bool = true;
}

impl TestingStream_u8 {
    pub const kCanAccessHeap: bool = false;
}

impl TestingStream_u16 {
    pub const kCanAccessHeap: bool = false;
}

// A Char stream backed by multiple source-stream provided off-heap chunks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u8_vtable {
    pub ProcessChunk: unsafe fn(*mut ChunkedStream_u8, *const u8, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u8 {
    pub vptr: *const rt::Table,
    pub source_: *mut ScriptCompiler_ExternalSourceStream,
    pub chunks_: __Cr_shared_ptr_vector_Chunk_58304,
}

pub static ChunkedStream_u8_VTABLE: rt::Const<(rt::VTable<ChunkedStream_u8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChunkedStream_u8_vtable { ProcessChunk: ChunkedStream_u8::ProcessChunk },
},));

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ChunkedStream_u8_VTABLE.0.0.slots as *const rt::Table;
        __Cr_shared_ptr_vector_Chunk_58304::dtor(&raw mut (*this).chunks_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u16_vtable {
    pub ProcessChunk: unsafe fn(*mut ChunkedStream_u16, *const u8, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u16 {
    pub vptr: *const rt::Table,
    pub source_: *mut ScriptCompiler_ExternalSourceStream,
    pub chunks_: __Cr_shared_ptr_vector_Chunk_573a1,
}

pub static ChunkedStream_u16_VTABLE: rt::Const<(rt::VTable<ChunkedStream_u16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ChunkedStream_u16_vtable { ProcessChunk: ChunkedStream_u16::ProcessChunk },
    },));

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ChunkedStream_u16_VTABLE.0.0.slots as *const rt::Table;
        __Cr_shared_ptr_vector_Chunk_573a1::dtor(&raw mut (*this).chunks_);
    }
}

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn new_ExternalSourceStream_ptr(source: *mut ScriptCompiler_ExternalSourceStream) -> Self {
        Self {
            vptr: &raw const ChunkedStream_u8_VTABLE.0.0.slots as *const rt::Table,
            source_: source,
            chunks_: __Cr_make_shared_vector_Chunk_0_684_a175d(),
        }
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn new_ExternalSourceStream_ptr(source: *mut ScriptCompiler_ExternalSourceStream) -> Self {
        Self {
            vptr: &raw const ChunkedStream_u16_VTABLE.0.0.slots as *const rt::Table,
            source_: source,
            chunks_: __Cr_make_shared_vector_Chunk_0_684_3a78b(),
        }
    }
}

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            vptr: &raw const ChunkedStream_u8_VTABLE.0.0.slots as *const rt::Table,
            source_: std::ptr::null_mut::<ScriptCompiler_ExternalSourceStream>(),
            chunks_: __Cr_shared_ptr_vector_Chunk_58304::new_shared_ptr_vector_Chunk_ref((*other).chunks_),
        }
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        Self {
            vptr: &raw const ChunkedStream_u16_VTABLE.0.0.slots as *const rt::Table,
            source_: std::ptr::null_mut::<ScriptCompiler_ExternalSourceStream>(),
            chunks_: __Cr_shared_ptr_vector_Chunk_573a1::new_shared_ptr_vector_Chunk_ref((*other).chunks_),
        }
    }
}

impl ChunkedStream_u8 {
    // The no_gc argument is only here because of the templated way this class
    // is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u8 {
        let chunk: *mut ChunkedStream_u8_Chunk = Self::FindChunk(this, pos, stats);
        let buffer_end = (*chunk).length;
        let buffer_pos: usize = buffer_end.min(pos.wrapping_sub((*chunk).position));
        Range_u8 { start: (*chunk).data.get().add(buffer_pos), end: (*chunk).data.get().add(buffer_end) }
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn GetDataAt(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range_u16 {
        let chunk: *mut ChunkedStream_u16_Chunk = Self::FindChunk(this, pos, stats);
        let buffer_end = (*chunk).length;
        let buffer_pos: usize = buffer_end.min(pos.wrapping_sub((*chunk).position));
        Range_u16 { start: (*chunk).data.get().add(buffer_pos), end: (*chunk).data.get().add(buffer_end) }
    }

    pub const kCanBeCloned: bool = true;
}

impl ChunkedStream_u8 {
    pub const kCanAccessHeap: bool = false;
}

impl ChunkedStream_u16 {
    pub const kCanAccessHeap: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u8_Chunk {
    pub data: unique_ptr_const_u8_array,
    // The logical position of data.
    pub position: usize,
    pub length: usize,
}

impl ChunkedStream_u8_Chunk {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            data: unique_ptr_const_u8_array::new(&raw mut (*p1).data),
            position: (*p1).position,
            length: (*p1).length,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u8_array::dtor(&raw mut (*this).data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream_u16_Chunk {
    pub data: unique_ptr_const_u16_array,
    // The logical position of data.
    pub position: usize,
    pub length: usize,
}

impl ChunkedStream_u16_Chunk {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            data: unique_ptr_const_u16_array::new(&raw mut (*p1).data),
            position: (*p1).position,
            length: (*p1).length,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u16_array::dtor(&raw mut (*this).data); }
}

impl ChunkedStream_u8_Chunk {
    #[inline]
    pub unsafe fn new_u8_ptr(data: *const u8, position: usize, length: usize) -> Self {
        Self { data: unique_ptr_const_u8_array::new_const_u8_ptr_e41f(data), position, length }
    }
}

impl ChunkedStream_u16_Chunk {
    #[inline]
    pub unsafe fn new_u16_ptr(data: *const u16, position: usize, length: usize) -> Self {
        Self { data: unique_ptr_const_u16_array::new_const_u16_ptr_ab72(data), position, length }
    }
}

impl ChunkedStream_u8_Chunk {
    #[inline]
    pub unsafe fn end_position(this: *const Self) -> usize { (*this).position.wrapping_add((*this).length) }
}

impl ChunkedStream_u16_Chunk {
    #[inline]
    pub unsafe fn end_position(this: *const Self) -> usize { (*this).position.wrapping_add((*this).length) }
}

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn FindChunk(
        this: *mut Self,
        position: usize,
        stats: *mut RuntimeCallStats,
    ) -> *mut ChunkedStream_u8_Chunk {
        while __Cr_vector_Chunk_a85c2::empty((*this).chunks_.op_arrow()) {
            Self::FetchChunk(this, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position
            >= ChunkedStream_u8_Chunk::end_position(__Cr_vector_Chunk_a85c2::back((*this).chunks_.op_arrow()))
            && (*__Cr_vector_Chunk_a85c2::back((*this).chunks_.op_arrow())).length > 0
        {
            Self::FetchChunk(
                this,
                ChunkedStream_u8_Chunk::end_position(__Cr_vector_Chunk_a85c2::back((*this).chunks_.op_arrow())),
                stats,
            );
        }
        // Walk backwards.
        let range_1 = base_Reversed_vector_Chunk_vector_Chunk_ref_104_68112((*this).chunks_.op_deref());
        let mut begin_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 = range_1.begin();
        let end_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 = range_1.end();
        while op_ne_eefb(begin_1, end_1) {
            let chunk: *mut ChunkedStream_u8_Chunk = begin_1.op_deref();
            if (*chunk).position <= position {
                return chunk;
            }
            __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4::op_inc(&raw mut begin_1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn FindChunk(
        this: *mut Self,
        position: usize,
        stats: *mut RuntimeCallStats,
    ) -> *mut ChunkedStream_u16_Chunk {
        while __Cr_vector_Chunk_72ce0::empty((*this).chunks_.op_arrow()) {
            Self::FetchChunk(this, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position
            >= ChunkedStream_u16_Chunk::end_position(__Cr_vector_Chunk_72ce0::back((*this).chunks_.op_arrow()))
            && (*__Cr_vector_Chunk_72ce0::back((*this).chunks_.op_arrow())).length > 0
        {
            Self::FetchChunk(
                this,
                ChunkedStream_u16_Chunk::end_position(__Cr_vector_Chunk_72ce0::back((*this).chunks_.op_arrow())),
                stats,
            );
        }
        // Walk backwards.
        let range_1 = base_Reversed_vector_Chunk_vector_Chunk_ref_104_bf8fa((*this).chunks_.op_deref());
        let mut begin_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde = range_1.begin();
        let end_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde = range_1.end();
        while op_ne_89d7(begin_1, end_1) {
            let chunk: *mut ChunkedStream_u16_Chunk = begin_1.op_deref();
            if (*chunk).position <= position {
                return chunk;
            }
            __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde::op_inc(&raw mut begin_1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn ProcessChunk(this: *mut Self, data: *const u8, mut position: usize, length: usize) {
        __Cr_vector_Chunk_a85c2::emplace_back_const_u8_ptr_usize_ref_usize(
            (*this).chunks_.op_arrow(),
            &mut { data },
            &raw mut position,
            &mut { length },
        );
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn ProcessChunk(this: *mut Self, data: *const u8, mut position: usize, length: usize) {
        __Cr_vector_Chunk_72ce0::emplace_back_const_u16_ptr_usize_ref_usize(
            (*this).chunks_.op_arrow(),
            &mut (data as *const u16),
            &raw mut position,
            &mut (length / size_of::<u16>()),
        );
    }
}

impl ChunkedStream_u8 {
    #[inline]
    pub unsafe fn FetchChunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        let _cmp = CmpLEImpl_usize_usize(position, String_::kMaxLength as usize);
        rt::check!(_cmp, V8_Fatal, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length: usize = ((**((*this).source_ as *const *const ScriptCompiler_ExternalSourceStream_vtable))
            .GetMoreData)((*this).source_, &raw mut data);
        let _cmp = CmpLEImpl_usize_usize(length, (String_::kMaxLength as usize).wrapping_sub(position));
        rt::check!(_cmp, V8_Fatal, c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position");
        Self::ProcessChunk(this, data, position, length);
    }
}

impl ChunkedStream_u16 {
    #[inline]
    pub unsafe fn FetchChunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        let _cmp = CmpLEImpl_usize_usize(position, String_::kMaxLength as usize);
        rt::check!(_cmp, V8_Fatal, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length: usize = ((**((*this).source_ as *const *const ScriptCompiler_ExternalSourceStream_vtable))
            .GetMoreData)((*this).source_, &raw mut data);
        let _cmp =
            CmpLEImpl_usize_usize(length / size_of::<u16>(), (String_::kMaxLength as usize).wrapping_sub(position));
        rt::check!(_cmp, V8_Fatal, c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position");
        Self::ProcessChunk(this, data, position, length);
    }
}

// A Char stream backed by multiple source-stream provided embedder-owned
// chunks, which can be either 8-bit (ONE_BYTE) or 16-bit (TWO_BYTE)
// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleUnbufferedCharacterStream_vtable {
    pub destroy: unsafe fn(*mut FlexibleUnbufferedCharacterStream),
    pub delete: unsafe fn(*mut FlexibleUnbufferedCharacterStream),
    pub can_be_cloned: unsafe fn(*const FlexibleUnbufferedCharacterStream) -> bool,
    pub Clone_: unsafe fn(*const FlexibleUnbufferedCharacterStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const FlexibleUnbufferedCharacterStream) -> bool,
    pub ReadBlock: unsafe fn(*mut FlexibleUnbufferedCharacterStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleUnbufferedCharacterStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub local_buffer_: [u16; 512],
    pub source_: *mut ScriptCompiler_FlexibleExternalSourceStream,
    pub chunks_: __Cr_shared_ptr_vector_Chunk_02c54,
}

pub static FlexibleUnbufferedCharacterStream_VTABLE: rt::Const<
    (rt::VTable<FlexibleUnbufferedCharacterStream_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlexibleUnbufferedCharacterStream_vtable {
        destroy: FlexibleUnbufferedCharacterStream::dtor,
        delete: |p0| unsafe {
            FlexibleUnbufferedCharacterStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: FlexibleUnbufferedCharacterStream::can_be_cloned,
        Clone_: FlexibleUnbufferedCharacterStream::Clone_,
        can_access_heap: FlexibleUnbufferedCharacterStream::can_access_heap,
        ReadBlock: FlexibleUnbufferedCharacterStream::ReadBlock,
    },
},));

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const FlexibleUnbufferedCharacterStream_VTABLE.0.0.slots as *const rt::Table;
        __Cr_shared_ptr_vector_Chunk_02c54::dtor(&raw mut (*this).chunks_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, pos: usize, source: *mut ScriptCompiler_FlexibleExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const FlexibleUnbufferedCharacterStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_ = source;
        (*this).chunks_ = __Cr_make_shared_vector_Chunk_0_684_ee18f();
        (*this).buffer_pos_ = pos;
    }

    pub const kCanBeCloned: bool = true;

    pub const kCanAccessHeap: bool = false;

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { Self::kCanAccessHeap }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { Self::kCanBeCloned }

    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        let chunk = Self::FindChunk(
            this,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        let offset: usize = position.wrapping_sub(chunk.position);
        if offset >= chunk.length_in_characters {
            (*this).buffer_start_ = FlexibleUnbufferedCharacterStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).buffer_end_ = FlexibleUnbufferedCharacterStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).buffer_cursor_ = FlexibleUnbufferedCharacterStream_ReadBlock_empty_buffer.p() as *const u16;
            return false;
        }
        if chunk.encoding == script_compiler_flexible_external_source_stream_chunk_encoding::kTwoByte {
            // Expose the raw 16-bit chunk memory directly
            let data = chunk.data as *const u16;
            (*this).buffer_start_ = data.add(offset);
            (*this).buffer_end_ = data.add(chunk.length_in_characters);
            (*this).buffer_cursor_ = (*this).buffer_start_;
        } else {
            // Widen 8-bit characters into the local buffer
            let to_read: usize = Self::kLocalBufferSize.min(chunk.length_in_characters.wrapping_sub(offset));
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                &raw mut (*this).local_buffer_ as *mut u16,
                chunk.data.add(offset),
                to_read,
            );
            (*this).buffer_start_ = &raw mut (*this).local_buffer_ as *const u16;
            (*this).buffer_end_ = (&raw mut (*this).local_buffer_ as *mut u16).add(to_read);
            (*this).buffer_cursor_ = (*this).buffer_start_;
        }
        true
    }
}

pub static FlexibleUnbufferedCharacterStream_ReadBlock_empty_buffer: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new_u16_ptr(
            std::ptr::null::<u16>(),
            std::ptr::null::<u16>(),
            std::ptr::null::<u16>(),
            Utf16CharacterStream::pos(other as *const Utf16CharacterStream),
        );
        (*this).vptr = &raw const FlexibleUnbufferedCharacterStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_ = (*other).source_;
        (*this).chunks_ = __Cr_shared_ptr_vector_Chunk_02c54::new_shared_ptr_vector_Chunk_ref((*other).chunks_);
    }

    pub const kLocalBufferSize: usize = 512;

    #[inline]
    pub unsafe fn FindChunk(
        this: *mut Self,
        position: usize,
        stats: *mut RuntimeCallStats,
    ) -> ScriptCompiler_FlexibleExternalSourceStream_Chunk {
        if __Cr_vector_Chunk_9d677::empty((*this).chunks_.op_arrow()) {
            Self::FetchChunk(this, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position
            >= ScriptCompiler_FlexibleExternalSourceStream_Chunk::end_position(__Cr_vector_Chunk_9d677::back(
                (*this).chunks_.op_arrow(),
            ))
            && (*__Cr_vector_Chunk_9d677::back((*this).chunks_.op_arrow())).length_in_characters > 0
        {
            Self::FetchChunk(
                this,
                ScriptCompiler_FlexibleExternalSourceStream_Chunk::end_position(__Cr_vector_Chunk_9d677::back(
                    (*this).chunks_.op_arrow(),
                )),
                stats,
            );
        }
        // Walk backwards.
        let range_1 = base_Reversed_vector_Chunk_vector_Chunk_ref_104_b518b((*this).chunks_.op_deref());
        let mut begin_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f = range_1.begin();
        let end_1: __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f = range_1.end();
        while op_ne_f23d(begin_1, end_1) {
            let chunk: *mut ScriptCompiler_FlexibleExternalSourceStream_Chunk = begin_1.op_deref();
            if (*chunk).position <= position {
                return *chunk;
            }
            __Cr_reverse_iterator___wrap_iter_Chunk_ptr_e0f8f::op_inc(&raw mut begin_1);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FetchChunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        let _cmp = CmpLEImpl_usize_usize(position, String_::kMaxLength as usize);
        rt::check!(_cmp, V8_Fatal, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk: ScriptCompiler_FlexibleExternalSourceStream_Chunk = ((**((*this).source_
            as *const *const ScriptCompiler_FlexibleExternalSourceStream_vtable))
            .GetNextChunk)((*this).source_);
        let _cmp =
            CmpLEImpl_usize_usize(chunk.length_in_characters, (String_::kMaxLength as usize).wrapping_sub(position));
        rt::check!(
            _cmp,
            V8_Fatal,
            c"chunk.length_in_characters <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        __Cr_vector_Chunk_9d677::emplace_back_Chunk((*this).chunks_.op_arrow(), &raw mut chunk);
    }
}

// Provides a buffered utf-16 view on the bytes from the underlying ByteStream.
// Chars are buffered if either the underlying stream isn't utf-16 or the
// underlying utf-16 stream might move (is on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_ChunkedStream_vtable {
    pub destroy: unsafe fn(*mut BufferedCharacterStream_ChunkedStream),
    pub delete: unsafe fn(*mut BufferedCharacterStream_ChunkedStream),
    pub can_be_cloned: unsafe fn(*const BufferedCharacterStream_ChunkedStream) -> bool,
    pub Clone_: unsafe fn(*const BufferedCharacterStream_ChunkedStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const BufferedCharacterStream_ChunkedStream) -> bool,
    pub ReadBlock: unsafe fn(*mut BufferedCharacterStream_ChunkedStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_ChunkedStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub buffer_: [u16; 512],
    pub byte_stream_: ChunkedStream_u8,
}

pub static BufferedCharacterStream_ChunkedStream_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStream_ChunkedStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStream_ChunkedStream_vtable {
        destroy: BufferedCharacterStream_ChunkedStream::dtor,
        delete: |p0| unsafe {
            BufferedCharacterStream_ChunkedStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream_ChunkedStream::can_be_cloned,
        Clone_: BufferedCharacterStream_ChunkedStream::Clone_,
        can_access_heap: BufferedCharacterStream_ChunkedStream::can_access_heap,
        ReadBlock: BufferedCharacterStream_ChunkedStream::ReadBlock,
    },
},));

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        ChunkedStream_u8::dtor(&raw mut (*this).byte_stream_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_ExternalStringStream_vtable {
    pub destroy: unsafe fn(*mut BufferedCharacterStream_ExternalStringStream),
    pub delete: unsafe fn(*mut BufferedCharacterStream_ExternalStringStream),
    pub can_be_cloned: unsafe fn(*const BufferedCharacterStream_ExternalStringStream) -> bool,
    pub Clone_: unsafe fn(*const BufferedCharacterStream_ExternalStringStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const BufferedCharacterStream_ExternalStringStream) -> bool,
    pub ReadBlock: unsafe fn(*mut BufferedCharacterStream_ExternalStringStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_ExternalStringStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub buffer_: [u16; 512],
    pub byte_stream_: ExternalStringStream_u8,
}

pub static BufferedCharacterStream_ExternalStringStream_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStream_ExternalStringStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStream_ExternalStringStream_vtable {
        destroy: BufferedCharacterStream_ExternalStringStream::dtor,
        delete: |p0| unsafe {
            BufferedCharacterStream_ExternalStringStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream_ExternalStringStream::can_be_cloned,
        Clone_: BufferedCharacterStream_ExternalStringStream::Clone_,
        can_access_heap: BufferedCharacterStream_ExternalStringStream::can_access_heap,
        ReadBlock: BufferedCharacterStream_ExternalStringStream::ReadBlock,
    },
},));

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        ExternalStringStream_u8::dtor(&raw mut (*this).byte_stream_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_OnHeapStream_vtable {
    pub destroy: unsafe fn(*mut BufferedCharacterStream_OnHeapStream),
    pub delete: unsafe fn(*mut BufferedCharacterStream_OnHeapStream),
    pub can_be_cloned: unsafe fn(*const BufferedCharacterStream_OnHeapStream) -> bool,
    pub Clone_: unsafe fn(*const BufferedCharacterStream_OnHeapStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const BufferedCharacterStream_OnHeapStream) -> bool,
    pub ReadBlock: unsafe fn(*mut BufferedCharacterStream_OnHeapStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_OnHeapStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub buffer_: [u16; 512],
    pub byte_stream_: OnHeapStream_u8,
}

pub static BufferedCharacterStream_OnHeapStream_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStream_OnHeapStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStream_OnHeapStream_vtable {
        destroy: BufferedCharacterStream_OnHeapStream::dtor,
        delete: |p0| unsafe {
            BufferedCharacterStream_OnHeapStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream_OnHeapStream::can_be_cloned,
        Clone_: BufferedCharacterStream_OnHeapStream::Clone_,
        can_access_heap: BufferedCharacterStream_OnHeapStream::can_access_heap,
        ReadBlock: BufferedCharacterStream_OnHeapStream::ReadBlock,
    },
},));

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_TestingStream_vtable {
    pub destroy: unsafe fn(*mut BufferedCharacterStream_TestingStream),
    pub delete: unsafe fn(*mut BufferedCharacterStream_TestingStream),
    pub can_be_cloned: unsafe fn(*const BufferedCharacterStream_TestingStream) -> bool,
    pub Clone_: unsafe fn(*const BufferedCharacterStream_TestingStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const BufferedCharacterStream_TestingStream) -> bool,
    pub ReadBlock: unsafe fn(*mut BufferedCharacterStream_TestingStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream_TestingStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub buffer_: [u16; 512],
    pub byte_stream_: TestingStream_u8,
}

pub static BufferedCharacterStream_TestingStream_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStream_TestingStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStream_TestingStream_vtable {
        destroy: BufferedCharacterStream_TestingStream::dtor,
        delete: |p0| unsafe {
            BufferedCharacterStream_TestingStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream_TestingStream::can_be_cloned,
        Clone_: BufferedCharacterStream_TestingStream::Clone_,
        can_access_heap: BufferedCharacterStream_TestingStream::can_access_heap,
        ReadBlock: BufferedCharacterStream_TestingStream::ReadBlock,
    },
},));

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream); }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn ctor_ExternalSourceStream_ptr(
        this: *mut Self,
        pos: usize,
        args: *mut ScriptCompiler_ExternalSourceStream,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ChunkedStream_u8::new_ExternalSourceStream_ptr(args);
        (*this).buffer_pos_ = pos;
    }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn ctor_80ee(
        this: *mut Self,
        pos: usize,
        args: Tagged_ExternalOneByteString,
        args_3: usize,
        args_4: usize,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ExternalStringStream_u8::new_Tagged_ExternalOneByteString(args, args_3, args_4);
        (*this).buffer_pos_ = pos;
    }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn ctor_a1cb(this: *mut Self, pos: usize, args: Handle_SeqOneByteString, args_3: usize, args_4: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_OnHeapStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = OnHeapStream_u8::new_Handle_SeqOneByteString(args, args_3, args_4);
        (*this).buffer_pos_ = pos;
    }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn ctor_const_u8_ptr_usize(this: *mut Self, pos: usize, args: *const u8, args_3: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_TestingStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = TestingStream_u8::new(args, args_3);
        (*this).buffer_pos_ = pos;
    }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream_u16::kCanBeCloned }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ExternalStringStream_u16::kCanBeCloned }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { OnHeapStream_u16::kCanBeCloned }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { TestingStream_u16::kCanBeCloned }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        rt::check!(Self::can_be_cloned(this), V8_Fatal, c"can_be_cloned()");
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        rt::check!(Self::can_be_cloned(this), V8_Fatal, c"can_be_cloned()");
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        rt::check!(Self::can_be_cloned(this), V8_Fatal, c"can_be_cloned()");
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        rt::check!(Self::can_be_cloned(this), V8_Fatal, c"can_be_cloned()");
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_start_ = &raw const (*this).buffer_[0];
        (*this).buffer_cursor_ = (*this).buffer_start_;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = ChunkedStream_u8::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u8::length(&raw mut range) == 0 {
            (*this).buffer_end_ = (*this).buffer_start_;
            return false;
        }
        let length: usize = Self::kBufferSize.min(Range_u8::length(&raw mut range));
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            &raw mut (*this).buffer_ as *mut u16,
            range.start,
            length,
        );
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16).add(length);
        true
    }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_start_ = &raw const (*this).buffer_[0];
        (*this).buffer_cursor_ = (*this).buffer_start_;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = ExternalStringStream_u8::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u8::length(&raw mut range) == 0 {
            (*this).buffer_end_ = (*this).buffer_start_;
            return false;
        }
        let length: usize = Self::kBufferSize.min(Range_u8::length(&raw mut range));
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            &raw mut (*this).buffer_ as *mut u16,
            range.start,
            length,
        );
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16).add(length);
        true
    }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_start_ = &raw const (*this).buffer_[0];
        (*this).buffer_cursor_ = (*this).buffer_start_;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = OnHeapStream_u8::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u8::length(&raw mut range) == 0 {
            (*this).buffer_end_ = (*this).buffer_start_;
            return false;
        }
        let length: usize = Self::kBufferSize.min(Range_u8::length(&raw mut range));
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            &raw mut (*this).buffer_ as *mut u16,
            range.start,
            length,
        );
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16).add(length);
        true
    }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_start_ = &raw const (*this).buffer_[0];
        (*this).buffer_cursor_ = (*this).buffer_start_;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = TestingStream_u8::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u8::length(&raw mut range) == 0 {
            (*this).buffer_end_ = (*this).buffer_start_;
            return false;
        }
        let length: usize = Self::kBufferSize.min(Range_u8::length(&raw mut range));
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            &raw mut (*this).buffer_ as *mut u16,
            range.start,
            length,
        );
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16).add(length);
        true
    }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { ChunkedStream_u8::kCanAccessHeap }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { ExternalStringStream_u8::kCanAccessHeap }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { OnHeapStream_u8::kCanAccessHeap }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { TestingStream_u8::kCanAccessHeap }
}

impl BufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ChunkedStream_u8::new(&raw const (*other).byte_stream_);
    }
}

impl BufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ExternalStringStream_u8::new(&raw const (*other).byte_stream_);
    }
}

impl BufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_OnHeapStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = OnHeapStream_u8::new(&raw const (*other).byte_stream_);
    }
}

impl BufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const BufferedCharacterStream_TestingStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = (*other).byte_stream_;
    }
}

impl BufferedCharacterStream_ChunkedStream {
    pub const kBufferSize: usize = 512;
}

impl BufferedCharacterStream_ExternalStringStream {
    pub const kBufferSize: usize = 512;
}

impl BufferedCharacterStream_OnHeapStream {
    pub const kBufferSize: usize = 512;
}

impl BufferedCharacterStream_TestingStream {
    pub const kBufferSize: usize = 512;
}

// Provides an unbuffered utf-16 view on the bytes from the underlying
// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_ChunkedStream {
    pub base: Utf16CharacterStream,
    pub byte_stream_: ChunkedStream_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_ChunkedStream_vtable {
    pub destroy: unsafe fn(*mut UnbufferedCharacterStream_ChunkedStream),
    pub delete: unsafe fn(*mut UnbufferedCharacterStream_ChunkedStream),
    pub can_be_cloned: unsafe fn(*const UnbufferedCharacterStream_ChunkedStream) -> bool,
    pub Clone_: unsafe fn(*const UnbufferedCharacterStream_ChunkedStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const UnbufferedCharacterStream_ChunkedStream) -> bool,
    pub ReadBlock: unsafe fn(*mut UnbufferedCharacterStream_ChunkedStream, usize) -> bool,
}

pub static UnbufferedCharacterStream_ChunkedStream_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStream_ChunkedStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStream_ChunkedStream_vtable {
        destroy: UnbufferedCharacterStream_ChunkedStream::dtor,
        delete: |p0| unsafe {
            UnbufferedCharacterStream_ChunkedStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream_ChunkedStream::can_be_cloned,
        Clone_: UnbufferedCharacterStream_ChunkedStream::Clone_,
        can_access_heap: UnbufferedCharacterStream_ChunkedStream::can_access_heap,
        ReadBlock: UnbufferedCharacterStream_ChunkedStream::ReadBlock,
    },
},));

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const UnbufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        ChunkedStream_u16::dtor(&raw mut (*this).byte_stream_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_ExternalStringStream {
    pub base: Utf16CharacterStream,
    pub byte_stream_: ExternalStringStream_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_ExternalStringStream_vtable {
    pub destroy: unsafe fn(*mut UnbufferedCharacterStream_ExternalStringStream),
    pub delete: unsafe fn(*mut UnbufferedCharacterStream_ExternalStringStream),
    pub can_be_cloned: unsafe fn(*const UnbufferedCharacterStream_ExternalStringStream) -> bool,
    pub Clone_: unsafe fn(*const UnbufferedCharacterStream_ExternalStringStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const UnbufferedCharacterStream_ExternalStringStream) -> bool,
    pub ReadBlock: unsafe fn(*mut UnbufferedCharacterStream_ExternalStringStream, usize) -> bool,
}

pub static UnbufferedCharacterStream_ExternalStringStream_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStream_ExternalStringStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStream_ExternalStringStream_vtable {
        destroy: UnbufferedCharacterStream_ExternalStringStream::dtor,
        delete: |p0| unsafe {
            UnbufferedCharacterStream_ExternalStringStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream_ExternalStringStream::can_be_cloned,
        Clone_: UnbufferedCharacterStream_ExternalStringStream::Clone_,
        can_access_heap: UnbufferedCharacterStream_ExternalStringStream::can_access_heap,
        ReadBlock: UnbufferedCharacterStream_ExternalStringStream::ReadBlock,
    },
},));

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const UnbufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        ExternalStringStream_u16::dtor(&raw mut (*this).byte_stream_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_OnHeapStream {
    pub base: Utf16CharacterStream,
    pub byte_stream_: OnHeapStream_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_OnHeapStream_vtable {
    pub destroy: unsafe fn(*mut UnbufferedCharacterStream_OnHeapStream),
    pub delete: unsafe fn(*mut UnbufferedCharacterStream_OnHeapStream),
    pub can_be_cloned: unsafe fn(*const UnbufferedCharacterStream_OnHeapStream) -> bool,
    pub Clone_: unsafe fn(*const UnbufferedCharacterStream_OnHeapStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const UnbufferedCharacterStream_OnHeapStream) -> bool,
    pub ReadBlock: unsafe fn(*mut UnbufferedCharacterStream_OnHeapStream, usize) -> bool,
}

pub static UnbufferedCharacterStream_OnHeapStream_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStream_OnHeapStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStream_OnHeapStream_vtable {
        destroy: UnbufferedCharacterStream_OnHeapStream::dtor,
        delete: |p0| unsafe {
            UnbufferedCharacterStream_OnHeapStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream_OnHeapStream::can_be_cloned,
        Clone_: UnbufferedCharacterStream_OnHeapStream::Clone_,
        can_access_heap: UnbufferedCharacterStream_OnHeapStream::can_access_heap,
        ReadBlock: UnbufferedCharacterStream_OnHeapStream::ReadBlock,
    },
},));

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_TestingStream {
    pub base: Utf16CharacterStream,
    pub byte_stream_: TestingStream_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream_TestingStream_vtable {
    pub destroy: unsafe fn(*mut UnbufferedCharacterStream_TestingStream),
    pub delete: unsafe fn(*mut UnbufferedCharacterStream_TestingStream),
    pub can_be_cloned: unsafe fn(*const UnbufferedCharacterStream_TestingStream) -> bool,
    pub Clone_: unsafe fn(*const UnbufferedCharacterStream_TestingStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const UnbufferedCharacterStream_TestingStream) -> bool,
    pub ReadBlock: unsafe fn(*mut UnbufferedCharacterStream_TestingStream, usize) -> bool,
}

pub static UnbufferedCharacterStream_TestingStream_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStream_TestingStream_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStream_TestingStream_vtable {
        destroy: UnbufferedCharacterStream_TestingStream::dtor,
        delete: |p0| unsafe {
            UnbufferedCharacterStream_TestingStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream_TestingStream::can_be_cloned,
        Clone_: UnbufferedCharacterStream_TestingStream::Clone_,
        can_access_heap: UnbufferedCharacterStream_TestingStream::can_access_heap,
        ReadBlock: UnbufferedCharacterStream_TestingStream::ReadBlock,
    },
},));

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream); }
}

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn ctor_ExternalSourceStream_ptr(
        this: *mut Self,
        pos: usize,
        args: *mut ScriptCompiler_ExternalSourceStream,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = &raw const UnbufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ChunkedStream_u16::new_ExternalSourceStream_ptr(args);
        (*this).base.buffer_pos_ = pos;
    }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn ctor_ed4e(
        this: *mut Self,
        pos: usize,
        args: Tagged_ExternalTwoByteString,
        args_3: usize,
        args_4: usize,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr =
            &raw const UnbufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ExternalStringStream_u16::new_Tagged_ExternalTwoByteString(args, args_3, args_4);
        (*this).base.buffer_pos_ = pos;
    }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn ctor_1b5d(this: *mut Self, pos: usize, args: Handle_SeqTwoByteString, args_3: usize, args_4: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = &raw const UnbufferedCharacterStream_OnHeapStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = OnHeapStream_u16::new_Handle_SeqTwoByteString(args, args_3, args_4);
        (*this).base.buffer_pos_ = pos;
    }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn ctor_const_u16_ptr_usize(this: *mut Self, pos: usize, args: *const u16, args_3: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = &raw const UnbufferedCharacterStream_TestingStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = TestingStream_u16::new(args, args_3);
        (*this).base.buffer_pos_ = pos;
    }
}

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { ChunkedStream_u16::kCanAccessHeap }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { ExternalStringStream_u16::kCanAccessHeap }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { OnHeapStream_u16::kCanAccessHeap }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { TestingStream_u16::kCanAccessHeap }
}

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream_u16::kCanBeCloned }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ExternalStringStream_u16::kCanBeCloned }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { OnHeapStream_u16::kCanBeCloned }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { TestingStream_u16::kCanBeCloned }
}

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        unique_ptr_Utf16CharacterStream::new_9969(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(this),
        ) as *mut Utf16CharacterStream)
    }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        unique_ptr_Utf16CharacterStream::new_9969(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(this),
        ) as *mut Utf16CharacterStream)
    }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        unique_ptr_Utf16CharacterStream::new_9969(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(this),
        ) as *mut Utf16CharacterStream)
    }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        unique_ptr_Utf16CharacterStream::new_9969(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(this),
        ) as *mut Utf16CharacterStream)
    }
}

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos_ = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = ChunkedStream_u16::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u16::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor_. So instead use
            // this static array.
            (*this).base.buffer_start_ =
                UnbufferedCharacterStream_ChunkedStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_end_ = UnbufferedCharacterStream_ChunkedStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_cursor_ =
                UnbufferedCharacterStream_ChunkedStream_ReadBlock_empty_buffer.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start_ = range.start;
        (*this).base.buffer_end_ = range.end;
        (*this).base.buffer_cursor_ = (*this).base.buffer_start_;
        true
    }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos_ = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = ExternalStringStream_u16::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u16::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor_. So instead use
            // this static array.
            (*this).base.buffer_start_ =
                UnbufferedCharacterStream_ExternalStringStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_end_ =
                UnbufferedCharacterStream_ExternalStringStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_cursor_ =
                UnbufferedCharacterStream_ExternalStringStream_ReadBlock_empty_buffer.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start_ = range.start;
        (*this).base.buffer_end_ = range.end;
        (*this).base.buffer_cursor_ = (*this).base.buffer_start_;
        true
    }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos_ = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = OnHeapStream_u16::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u16::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor_. So instead use
            // this static array.
            (*this).base.buffer_start_ =
                UnbufferedCharacterStream_OnHeapStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_end_ = UnbufferedCharacterStream_OnHeapStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_cursor_ =
                UnbufferedCharacterStream_OnHeapStream_ReadBlock_empty_buffer.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start_ = range.start;
        (*this).base.buffer_end_ = range.end;
        (*this).base.buffer_cursor_ = (*this).base.buffer_start_;
        true
    }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos_ = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = TestingStream_u16::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u16::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor_. So instead use
            // this static array.
            (*this).base.buffer_start_ =
                UnbufferedCharacterStream_TestingStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_end_ = UnbufferedCharacterStream_TestingStream_ReadBlock_empty_buffer.p() as *const u16;
            (*this).base.buffer_cursor_ =
                UnbufferedCharacterStream_TestingStream_ReadBlock_empty_buffer.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start_ = range.start;
        (*this).base.buffer_end_ = range.end;
        (*this).base.buffer_cursor_ = (*this).base.buffer_start_;
        true
    }
}

// We should not set the buffer pointers to nullptr to avoid undefined
// behavior, for example when incrementing buffer_cursor_. So instead use
// this static array.
pub static UnbufferedCharacterStream_TestingStream_ReadBlock_empty_buffer: rt::Const<[u16; 1]> =
    rt::Const::new(rt::zeroed());

pub static UnbufferedCharacterStream_ExternalStringStream_ReadBlock_empty_buffer: rt::Const<[u16; 1]> =
    rt::Const::new(rt::zeroed());

pub static UnbufferedCharacterStream_OnHeapStream_ReadBlock_empty_buffer: rt::Const<[u16; 1]> =
    rt::Const::new(rt::zeroed());

pub static UnbufferedCharacterStream_ChunkedStream_ReadBlock_empty_buffer: rt::Const<[u16; 1]> =
    rt::Const::new(rt::zeroed());

impl UnbufferedCharacterStream_ChunkedStream {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream_: ChunkedStream_u16::new(&raw const (*other).byte_stream_),
        };
        this.base.vptr = &raw const UnbufferedCharacterStream_ChunkedStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UnbufferedCharacterStream_ExternalStringStream {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream_: ExternalStringStream_u16::new(&raw const (*other).byte_stream_),
        };
        this.base.vptr = &raw const UnbufferedCharacterStream_ExternalStringStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UnbufferedCharacterStream_OnHeapStream {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream_: OnHeapStream_u16::new(&raw const (*other).byte_stream_),
        };
        this.base.vptr = &raw const UnbufferedCharacterStream_OnHeapStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl UnbufferedCharacterStream_TestingStream {
    #[inline]
    pub unsafe fn new(other: *const Self) -> Self {
        let mut this = Self { base: Utf16CharacterStream::new(), byte_stream_: (*other).byte_stream_ };
        this.base.vptr = &raw const UnbufferedCharacterStream_TestingStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// Provides an unbuffered utf-16 view on the bytes from the underlying
// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatingCharacterStream {
    pub base: UnbufferedCharacterStream_OnHeapStream,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatingCharacterStream_vtable {
    pub destroy: unsafe fn(*mut RelocatingCharacterStream),
    pub delete: unsafe fn(*mut RelocatingCharacterStream),
    pub can_be_cloned: unsafe fn(*const RelocatingCharacterStream) -> bool,
    pub Clone_: unsafe fn(*const RelocatingCharacterStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const RelocatingCharacterStream) -> bool,
    pub ReadBlock: unsafe fn(*mut RelocatingCharacterStream, usize) -> bool,
}

pub static RelocatingCharacterStream_VTABLE: rt::Const<(rt::VTable<RelocatingCharacterStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RelocatingCharacterStream_vtable {
            destroy: RelocatingCharacterStream::dtor,
            delete: |p0| unsafe {
                RelocatingCharacterStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| unsafe {
                UnbufferedCharacterStream_OnHeapStream::can_be_cloned(
                    p0 as *const UnbufferedCharacterStream_OnHeapStream,
                )
            },
            Clone_: |p0| unsafe {
                UnbufferedCharacterStream_OnHeapStream::Clone_(p0 as *const UnbufferedCharacterStream_OnHeapStream)
            },
            can_access_heap: |p0| unsafe {
                UnbufferedCharacterStream_OnHeapStream::can_access_heap(
                    p0 as *const UnbufferedCharacterStream_OnHeapStream,
                )
            },
            ReadBlock: |p0, p1| unsafe {
                UnbufferedCharacterStream_OnHeapStream::ReadBlock(p0 as *mut UnbufferedCharacterStream_OnHeapStream, p1)
            },
        },
    },));

impl RelocatingCharacterStream {
    #[inline]
    pub unsafe fn ctor_de05(
        this: *mut Self,
        isolate: *mut Isolate,
        pos: usize,
        args: Handle_SeqTwoByteString,
        args_4: usize,
        args_5: usize,
    ) {
        UnbufferedCharacterStream_OnHeapStream::ctor_1b5d(
            this as *mut UnbufferedCharacterStream_OnHeapStream,
            pos,
            args,
            args_4,
            args_5,
        );
        (*this).base.base.vptr = &raw const RelocatingCharacterStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        LocalHeap::AddGCEpilogueCallback(
            Isolate::main_thread_local_heap(isolate),
            Some(Self::UpdateBufferPointersCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LocalHeap::RemoveGCEpilogueCallback(
            Isolate::main_thread_local_heap((*this).isolate_),
            Some(Self::UpdateBufferPointersCallback),
            this as *mut rt::c_void,
        );
        UnbufferedCharacterStream_OnHeapStream::dtor(this as *mut UnbufferedCharacterStream_OnHeapStream);
    }

    #[inline]
    pub unsafe fn UpdateBufferPointersCallback(stream: *mut rt::c_void) {
        Self::UpdateBufferPointers(stream as *mut Self);
    }

    #[inline]
    pub unsafe fn UpdateBufferPointers(this: *mut Self) {
        let mut no_gc = DisallowGarbageCollection::new();
        let range = OnHeapStream_u16::GetDataAt(
            &raw mut (*this).base.byte_stream_,
            (*this).base.base.buffer_pos_,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if range.start != (*this).base.base.buffer_start_ {
            (*this).base.base.buffer_cursor_ =
                range.start.offset(rt::ptr_diff((*this).base.base.buffer_cursor_, (*this).base.base.buffer_start_));
            (*this).base.base.buffer_start_ = range.start;
            (*this).base.base.buffer_end_ = range.end;
        }
    }
}

// ----------------------------------------------------------------------------
// BufferedUtf16CharacterStreams
//
// A buffered character stream based on a random access character
// source (ReadBlock can be called with pos() pointing to any position,
// even positions before the current).
//
// TODO(verwaest): Remove together with Utf8 external streaming streams.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedUtf16CharacterStream_vtable {
    pub destroy: unsafe fn(*mut BufferedUtf16CharacterStream),
    pub delete: unsafe fn(*mut BufferedUtf16CharacterStream),
    pub can_be_cloned: unsafe fn(*const BufferedUtf16CharacterStream) -> bool,
    pub Clone_: unsafe fn(*const BufferedUtf16CharacterStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const BufferedUtf16CharacterStream) -> bool,
    pub ReadBlock: unsafe fn(*mut BufferedUtf16CharacterStream, usize) -> bool,
    pub FillBuffer: unsafe fn(*mut BufferedUtf16CharacterStream, usize) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedUtf16CharacterStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    // Fixed sized buffer that this class reads from.
    // The base class' buffer_start_ should always point to buffer_.
    pub buffer_: [u16; 512],
}

pub static BufferedUtf16CharacterStream_VTABLE: rt::Const<(rt::VTable<BufferedUtf16CharacterStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BufferedUtf16CharacterStream_vtable {
            destroy: BufferedUtf16CharacterStream::dtor,
            delete: |p0| unsafe {
                BufferedUtf16CharacterStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            Clone_: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            ReadBlock: BufferedUtf16CharacterStream::ReadBlock,
            FillBuffer: |p0, p1| rt::pure_virtual(),
        },
    },));

impl BufferedUtf16CharacterStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream); }

    pub const kBufferSize: usize = 512;

    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const BufferedUtf16CharacterStream_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new_u16_ptr(
            &raw mut (*this).buffer_ as *const u16,
            &raw mut (*this).buffer_ as *const u16,
            &raw mut (*this).buffer_ as *const u16,
            0,
        );
        (*this).vptr = &raw const BufferedUtf16CharacterStream_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_cursor_ = &raw mut (*this).buffer_ as *const u16;
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16)
            .add(Utf8ExternalStreamingStream::FillBuffer(this as *mut Utf8ExternalStreamingStream, position));
        (*this).buffer_cursor_ < (*this).buffer_end_
    }
}

pub static kWindows1252ToUC16: rt::Const<[u16; 256]> = rt::Const::new([
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x000A, 0x000B, 0x000C, 0x000D, 0x000E, 0x000F, 0x0010, 0x0011, 0x0012, 0x0013,
    0x0014, 0x0015, 0x0016, 0x0017, 0x0018, 0x0019, 0x001A, 0x001B, 0x001C, 0x001D, 0x001E, 0x001F, 0x0020, 0x0021,
    0x0022, 0x0023, 0x0024, 0x0025, 0x0026, 0x0027, 0x0028, 0x0029, 0x002A, 0x002B, 0x002C, 0x002D, 0x002E, 0x002F,
    0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035, 0x0036, 0x0037, 0x0038, 0x0039, 0x003A, 0x003B, 0x003C, 0x003D,
    0x003E, 0x003F, 0x0040, 0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0046, 0x0047, 0x0048, 0x0049, 0x004A, 0x004B,
    0x004C, 0x004D, 0x004E, 0x004F, 0x0050, 0x0051, 0x0052, 0x0053, 0x0054, 0x0055, 0x0056, 0x0057, 0x0058, 0x0059,
    0x005A, 0x005B, 0x005C, 0x005D, 0x005E, 0x005F, 0x0060, 0x0061, 0x0062, 0x0063, 0x0064, 0x0065, 0x0066, 0x0067,
    0x0068, 0x0069, 0x006A, 0x006B, 0x006C, 0x006D, 0x006E, 0x006F, 0x0070, 0x0071, 0x0072, 0x0073, 0x0074, 0x0075,
    0x0076, 0x0077, 0x0078, 0x0079, 0x007A, 0x007B, 0x007C, 0x007D, 0x007E, 0x007F, 0x20AC, 0x0081, 0x201A, 0x0192,
    0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018,
    0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
    0x00A0, 0x00A1, 0x00A2, 0x00A3, 0x00A4, 0x00A5, 0x00A6, 0x00A7, 0x00A8, 0x00A9, 0x00AA, 0x00AB, 0x00AC, 0x00AD,
    0x00AE, 0x00AF, 0x00B0, 0x00B1, 0x00B2, 0x00B3, 0x00B4, 0x00B5, 0x00B6, 0x00B7, 0x00B8, 0x00B9, 0x00BA, 0x00BB,
    0x00BC, 0x00BD, 0x00BE, 0x00BF, 0x00C0, 0x00C1, 0x00C2, 0x00C3, 0x00C4, 0x00C5, 0x00C6, 0x00C7, 0x00C8, 0x00C9,
    0x00CA, 0x00CB, 0x00CC, 0x00CD, 0x00CE, 0x00CF, 0x00D0, 0x00D1, 0x00D2, 0x00D3, 0x00D4, 0x00D5, 0x00D6, 0x00D7,
    0x00D8, 0x00D9, 0x00DA, 0x00DB, 0x00DC, 0x00DD, 0x00DE, 0x00DF, 0x00E0, 0x00E1, 0x00E2, 0x00E3, 0x00E4, 0x00E5,
    0x00E6, 0x00E7, 0x00E8, 0x00E9, 0x00EA, 0x00EB, 0x00EC, 0x00ED, 0x00EE, 0x00EF, 0x00F0, 0x00F1, 0x00F2, 0x00F3,
    0x00F4, 0x00F5, 0x00F6, 0x00F7, 0x00F8, 0x00F9, 0x00FA, 0x00FB, 0x00FC, 0x00FD, 0x00FE, 0x00FF,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Windows1252CharacterStream_vtable {
    pub destroy: unsafe fn(*mut Windows1252CharacterStream),
    pub delete: unsafe fn(*mut Windows1252CharacterStream),
    pub can_be_cloned: unsafe fn(*const Windows1252CharacterStream) -> bool,
    pub Clone_: unsafe fn(*const Windows1252CharacterStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const Windows1252CharacterStream) -> bool,
    pub ReadBlock: unsafe fn(*mut Windows1252CharacterStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Windows1252CharacterStream {
    pub vptr: *const rt::Table,
    // Fields describing the location of the current buffer physically in memory,
    // and semantically within the source string.
    //
    //                  0              buffer_pos_   pos()
    //                  |                        |   |
    //                  v________________________v___v_____________
    //                  |                        |        |        |
    //   Source string: |                        | Buffer |        |
    //                  |________________________|________|________|
    //                                           ^   ^    ^
    //                                           |   |    |
    //                   Pointers:   buffer_start_   |    buffer_end_
    //                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
    pub buffer_: [u16; 512],
    pub byte_stream_: ChunkedStream_u8,
}

pub static Windows1252CharacterStream_VTABLE: rt::Const<(rt::VTable<Windows1252CharacterStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Windows1252CharacterStream_vtable {
            destroy: Windows1252CharacterStream::dtor,
            delete: |p0| unsafe {
                Windows1252CharacterStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: Windows1252CharacterStream::can_be_cloned,
            Clone_: Windows1252CharacterStream::Clone_,
            can_access_heap: Windows1252CharacterStream::can_access_heap,
            ReadBlock: Windows1252CharacterStream::ReadBlock,
        },
    },));

impl Windows1252CharacterStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ChunkedStream_u8::dtor(&raw mut (*this).byte_stream_);
        Utf16CharacterStream::dtor(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, pos: usize, source_stream: *mut ScriptCompiler_ExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const Windows1252CharacterStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ChunkedStream_u8::new_ExternalSourceStream_ptr(source_stream);
        (*this).buffer_pos_ = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream_u16::kCanBeCloned }

    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        rt::check!(Self::can_be_cloned(this), V8_Fatal, c"can_be_cloned()");
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn ReadBlock(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos_ = position;
        (*this).buffer_start_ = &raw const (*this).buffer_[0];
        (*this).buffer_cursor_ = (*this).buffer_start_;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = ChunkedStream_u8::GetDataAt(
            &raw mut (*this).byte_stream_,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range_u8::length(&raw mut range) == 0 {
            (*this).buffer_end_ = (*this).buffer_start_;
            return false;
        }
        let length: usize = Self::kBufferSize.min(Range_u8::length(&raw mut range));
        transform_const_u8_ptr_u16_ptr_Lambda(
            range.start,
            range.start.add(length),
            &raw mut (*this).buffer_[0],
            Windows1252CharacterStream_ReadBlock_Lambda { _empty: 0 },
        );
        (*this).buffer_end_ = (&raw mut (*this).buffer_ as *mut u16).add(length);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Windows1252CharacterStream_ReadBlock_Lambda {
    pub _empty: u8,
}

impl Windows1252CharacterStream_ReadBlock_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> u16 { *(kWindows1252ToUC16.p() as *const u16).offset(c as isize) }
}

impl Windows1252CharacterStream {
    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { ChunkedStream_u8::kCanAccessHeap }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = &raw const Windows1252CharacterStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_stream_ = ChunkedStream_u8::new(&raw const (*other).byte_stream_);
    }

    pub const kBufferSize: usize = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream {
    pub base: BufferedUtf16CharacterStream,
    pub chunks_: __Cr_shared_ptr_vector_Chunk_7aec7,
    pub current_: Utf8ExternalStreamingStream_Position,
    pub source_stream_: *mut ScriptCompiler_ExternalSourceStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream_vtable {
    pub destroy: unsafe fn(*mut Utf8ExternalStreamingStream),
    pub delete: unsafe fn(*mut Utf8ExternalStreamingStream),
    pub can_be_cloned: unsafe fn(*const Utf8ExternalStreamingStream) -> bool,
    pub Clone_: unsafe fn(*const Utf8ExternalStreamingStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const Utf8ExternalStreamingStream) -> bool,
    pub ReadBlock: unsafe fn(*mut Utf8ExternalStreamingStream, usize) -> bool,
    pub FillBuffer: unsafe fn(*mut Utf8ExternalStreamingStream, usize) -> usize,
}

pub static Utf8ExternalStreamingStream_VTABLE: rt::Const<(rt::VTable<Utf8ExternalStreamingStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Utf8ExternalStreamingStream_vtable {
            destroy: Utf8ExternalStreamingStream::dtor,
            delete: |p0| unsafe {
                Utf8ExternalStreamingStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: Utf8ExternalStreamingStream::can_be_cloned,
            Clone_: Utf8ExternalStreamingStream::Clone_,
            can_access_heap: Utf8ExternalStreamingStream::can_access_heap,
            ReadBlock: |p0, p1| unsafe {
                BufferedUtf16CharacterStream::ReadBlock(p0 as *mut BufferedUtf16CharacterStream, p1)
            },
            FillBuffer: Utf8ExternalStreamingStream::FillBuffer,
        },
    },));

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, source_stream: *mut ScriptCompiler_ExternalSourceStream) {
        BufferedUtf16CharacterStream::ctor(this as *mut BufferedUtf16CharacterStream);
        (*this).base.vptr = &raw const Utf8ExternalStreamingStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_make_shared_vector_Chunk_0_684_f355f();
        (*this).current_ = Utf8ExternalStreamingStream_Position {
            chunk_no: 0,
            pos: Utf8ExternalStreamingStream_StreamPosition {
                bytes: 0,
                chars: 0,
                incomplete_char: 0,
                state: Utf8DfaDecoder::kAccept,
            },
        };
        (*this).source_stream_ = source_stream;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_shared_ptr_vector_Chunk_7aec7::dtor(&raw mut (*this).chunks_);
        BufferedUtf16CharacterStream::dtor(this as *mut BufferedUtf16CharacterStream);
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> unique_ptr_Utf16CharacterStream {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor_Utf8ExternalStreamingStream_ref(p_1, this);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

// A position within the data stream. It stores:
// - The 'physical' position (# of bytes in the stream),
// - the 'logical' position (# of ucs-2 characters, also within the stream),
// - a possibly incomplete utf-8 char at the current 'physical' position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream_StreamPosition {
    pub bytes: usize,
    pub chars: usize,
    pub incomplete_char: u32,
    pub state: Utf8DfaDecoder_State,
}

// Position contains a StreamPosition and the index of the chunk the position
// points into. (The chunk_no could be derived from pos, but that'd be
// an expensive search through all chunks.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream_Position {
    pub chunk_no: usize,
    pub pos: Utf8ExternalStreamingStream_StreamPosition,
}

// A chunk in the list of chunks, containing:
// - The chunk data (data pointer and length), and
// - the position at the first byte of the chunk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream_Chunk {
    pub data: unique_ptr_const_u8_array,
    pub length: usize,
    pub start: Utf8ExternalStreamingStream_StreamPosition,
}

impl Utf8ExternalStreamingStream_Chunk {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { data: unique_ptr_const_u8_array::new(&raw mut (*p1).data), length: (*p1).length, start: (*p1).start }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_u8_array::dtor(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn new_u8_ptr(
        data: *const u8,
        length: usize,
        start: Utf8ExternalStreamingStream_StreamPosition,
    ) -> Self {
        Self { data: unique_ptr_const_u8_array::new_const_u8_ptr_e41f(data), length, start }
    }
}

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn ctor_Utf8ExternalStreamingStream_ref(this: *mut Self, source_stream: *const Self) {
        BufferedUtf16CharacterStream::ctor(this as *mut BufferedUtf16CharacterStream);
        (*this).base.vptr = &raw const Utf8ExternalStreamingStream_VTABLE.0.0.slots as *const rt::Table;
        (*this).chunks_ = __Cr_shared_ptr_vector_Chunk_7aec7::new_shared_ptr_vector_Chunk_ref((*source_stream).chunks_);
        (*this).current_ = Utf8ExternalStreamingStream_Position {
            chunk_no: 0,
            pos: Utf8ExternalStreamingStream_StreamPosition {
                bytes: 0,
                chars: 0,
                incomplete_char: 0,
                state: Utf8DfaDecoder::kAccept,
            },
        };
        (*this).source_stream_ = std::ptr::null_mut::<ScriptCompiler_ExternalSourceStream>();
    }

    #[inline]
    pub unsafe fn GetChunk(this: *mut Self, chunk_no: usize) -> *mut Utf8ExternalStreamingStream_Chunk {
        __Cr_vector_Chunk_c13ac::op_index((*this).chunks_.op_deref(), chunk_no)
    }

    pub unsafe fn SkipToPosition(this: *mut Self, position: usize) -> bool {
        // Already there? Then return immediately.
        if (*this).current_.pos.chars == position {
            return true;
        }
        let chunk: *const Utf8ExternalStreamingStream_Chunk = Self::GetChunk(this, (*this).current_.chunk_no);
        let mut state = (*chunk).start.state;
        let mut incomplete_char = (*chunk).start.incomplete_char;
        let it: usize = (*this).current_.pos.bytes.wrapping_sub((*chunk).start.bytes);
        let mut cursor: *const u8 = (*chunk).data.get().add(it);
        let end: *const u8 = (*chunk).data.get().add((*chunk).length);
        let mut chars = (*this).current_.pos.chars;
        if (*this).current_.pos.bytes < 3 && chars == 0 {
            while cursor < end {
                let t = Utf8::ValueOfIncremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
                if t == Utf8::kIncomplete {
                    continue;
                }
                if t != kUtf8Bom {
                    chars = chars.wrapping_add(1);
                    if t > Utf16::kMaxNonSurrogateCharCode {
                        chars = chars.wrapping_add(1);
                    }
                }
                break;
            }
        }
        while cursor < end && chars < position {
            let t = Utf8::ValueOfIncremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
            if t != Utf8::kIncomplete {
                chars = chars.wrapping_add(1);
                if t > Utf16::kMaxNonSurrogateCharCode {
                    chars = chars.wrapping_add(1);
                }
            }
        }
        (*this).current_.pos.bytes =
            (*chunk).start.bytes.wrapping_add(rt::ptr_diff(cursor, (*chunk).data.get()) as usize);
        (*this).current_.pos.chars = chars;
        (*this).current_.pos.incomplete_char = incomplete_char;
        (*this).current_.pos.state = state;
        (*this).current_.chunk_no = (*this).current_.chunk_no.wrapping_add((cursor == end) as usize);
        (*this).current_.pos.chars == position
    }

    pub unsafe fn FillBufferFromCurrentChunk(this: *mut Self) {
        let chunk: *const Utf8ExternalStreamingStream_Chunk = Self::GetChunk(this, (*this).current_.chunk_no);
        // The buffer_ is writable, but buffer_*_ members are const. So we get a
        // non-const pointer into buffer that points to the same char as buffer_end_.
        let mut output_cursor: *mut u16 = (&raw mut (*this).base.buffer_ as *mut u16).offset(rt::ptr_diff(
            (*(this as *mut Utf16CharacterStream)).buffer_end_,
            (*(this as *mut Utf16CharacterStream)).buffer_start_,
        ));
        let mut state = (*this).current_.pos.state;
        let mut incomplete_char = (*this).current_.pos.incomplete_char;
        // If the current chunk is the last (empty) chunk we'll have to process
        // any left-over, partial characters.
        if (*chunk).length == 0 {
            let t = Utf8::ValueOfIncrementalFinish(&raw mut state);
            if t != Utf8::kBufferEmpty {
                *output_cursor = t as u16;
                (*(this as *mut Utf16CharacterStream)).buffer_end_ =
                    (*(this as *mut Utf16CharacterStream)).buffer_end_.add(1);
                (*this).current_.pos.chars = (*this).current_.pos.chars.wrapping_add(1);
                (*this).current_.pos.incomplete_char = 0;
                (*this).current_.pos.state = state;
            }
            return;
        }
        let it: usize = (*this).current_.pos.bytes.wrapping_sub((*chunk).start.bytes);
        let mut cursor: *const u8 = (*chunk).data.get().add(it);
        let end: *const u8 = (*chunk).data.get().add((*chunk).length);
        // Deal with possible BOM.
        if (*this).current_.pos.bytes < 3 && (*this).current_.pos.chars == 0 {
            while cursor < end {
                let t = Utf8::ValueOfIncremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
                if t < kUtf8Bom {
                    let v_1 = output_cursor;
                    output_cursor = v_1.add(1);
                    *v_1 = t as u16;
                } else if t == Utf8::kIncomplete {
                    continue;
                } else if t != kUtf8Bom {
                    if t <= Utf16::kMaxNonSurrogateCharCode {
                        let v_2 = output_cursor;
                        output_cursor = v_2.add(1);
                        *v_2 = t as u16;
                    } else {
                        let v_3 = output_cursor;
                        output_cursor = v_3.add(1);
                        *v_3 = Utf16::LeadSurrogate(t);
                        let v_4 = output_cursor;
                        output_cursor = v_4.add(1);
                        *v_4 = Utf16::TrailSurrogate(t);
                    }
                }
                break;
            }
        }
        let max_buffer_end: *const u16 =
            (*(this as *mut Utf16CharacterStream)).buffer_start_.add(BufferedUtf16CharacterStream::kBufferSize);
        while cursor < end && (output_cursor.add(1) as *const u16) < max_buffer_end {
            let t = Utf8::ValueOfIncremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
            if t <= Utf16::kMaxNonSurrogateCharCode {
                let v_5 = output_cursor;
                output_cursor = v_5.add(1);
                *v_5 = t as u16;
            } else if t == Utf8::kIncomplete {
                continue;
            } else {
                let v_6 = output_cursor;
                output_cursor = v_6.add(1);
                *v_6 = Utf16::LeadSurrogate(t);
                let v_7 = output_cursor;
                output_cursor = v_7.add(1);
                *v_7 = Utf16::TrailSurrogate(t);
            }
            // Fast path for ascii sequences.
            let remaining = rt::ptr_diff(end, cursor) as usize;
            let max_buffer = rt::ptr_diff(max_buffer_end, output_cursor) as usize;
            let max_length = remaining.min(max_buffer) as i32;
            let ascii_length = NonAsciiStart(cursor, max_length as u32) as i32;
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(output_cursor, cursor, ascii_length as usize);
            cursor = cursor.offset(ascii_length as isize);
            output_cursor = output_cursor.offset(ascii_length as isize);
        }
        (*this).current_.pos.bytes =
            (*chunk).start.bytes.wrapping_add(rt::ptr_diff(cursor, (*chunk).data.get()) as usize);
        (*this).current_.pos.chars = (*this)
            .current_
            .pos
            .chars
            .wrapping_add(rt::ptr_diff(output_cursor, (*(this as *mut Utf16CharacterStream)).buffer_end_) as usize);
        (*this).current_.pos.incomplete_char = incomplete_char;
        (*this).current_.pos.state = state;
        (*this).current_.chunk_no = (*this).current_.chunk_no.wrapping_add((cursor == end) as usize);
        (*(this as *mut Utf16CharacterStream)).buffer_end_ = output_cursor;
    }

    pub unsafe fn FetchChunk(this: *mut Self) -> bool {
        let _cmp = CmpLEImpl_usize_usize((*this).current_.pos.bytes, String_::kMaxLength as usize);
        rt::check!(_cmp, V8_Fatal, c"current_.pos.bytes <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk: *const u8 = std::ptr::null::<u8>();
        let mut length: usize = ((**((*this).source_stream_
            as *const *const ScriptCompiler_ExternalSourceStream_vtable))
            .GetMoreData)((*this).source_stream_, &raw mut chunk);
        let _cmp =
            CmpLEImpl_usize_usize(length, (String_::kMaxLength as usize).wrapping_sub((*this).current_.pos.bytes));
        rt::check!(_cmp, V8_Fatal, c"length <= static_cast<size_t>(v8::String::kMaxLength) - current_.pos.bytes");
        __Cr_vector_Chunk_c13ac::emplace_back_u8_ptr_ref_7117(
            (*this).chunks_.op_arrow(),
            &raw mut chunk,
            &raw mut length,
            &raw mut (*this).current_.pos,
        );
        length > 0
    }

    pub unsafe fn SearchPosition(this: *mut Self, position: usize) {
        // If current_ already points to the right position, we're done.
        //
        // This is expected to be the common case, since we typically call
        // FillBuffer right after the current buffer.
        if (*this).current_.pos.chars == position {
            return;
        }
        // No chunks. Fetch at least one, so we can assume !chunks_->empty() below.
        if __Cr_vector_Chunk_c13ac::empty((*this).chunks_.op_arrow()) {
            Self::FetchChunk(this);
        }
        // Search for the last chunk whose start position is less or equal to
        // position.
        let mut chunk_no: usize = __Cr_vector_Chunk_c13ac::size((*this).chunks_.op_arrow()).wrapping_sub(1);
        while chunk_no > 0 && (*Self::GetChunk(this, chunk_no)).start.chars > position {
            chunk_no = chunk_no.wrapping_sub(1);
        }
        // Did we find the terminating (zero-length) chunk? Then we're seeking
        // behind the end of the data, and position does not exist.
        // Set current_ to point to the terminating chunk.
        if (*Self::GetChunk(this, chunk_no)).length == 0 {
            (*this).current_ =
                Utf8ExternalStreamingStream_Position { chunk_no, pos: (*Self::GetChunk(this, chunk_no)).start };
            return;
        }
        // Did we find the non-last chunk? Then our position must be within chunk_no.
        if chunk_no.wrapping_add(1) < __Cr_vector_Chunk_c13ac::size((*this).chunks_.op_arrow()) {
            // Fancy-pants optimization for ASCII chunks within a utf-8 stream.
            // (Many web sites declare utf-8 encoding, but use only (or almost only) the
            //  ASCII subset for their JavaScript sources. We can exploit this, by
            //  checking whether the # bytes in a chunk are equal to the # chars, and if
            //  so avoid the expensive SkipToPosition.)
            let ascii_only_chunk: bool = (*Self::GetChunk(this, chunk_no)).start.incomplete_char == 0
                && (*Self::GetChunk(this, chunk_no)).start.state == Utf8DfaDecoder::kAccept
                && (*Self::GetChunk(this, chunk_no.wrapping_add(1)))
                    .start
                    .bytes
                    .wrapping_sub((*Self::GetChunk(this, chunk_no)).start.bytes)
                    == (*Self::GetChunk(this, chunk_no.wrapping_add(1)))
                        .start
                        .chars
                        .wrapping_sub((*Self::GetChunk(this, chunk_no)).start.chars);
            if ascii_only_chunk {
                let skip: usize = position.wrapping_sub((*Self::GetChunk(this, chunk_no)).start.chars);
                (*this).current_ = Utf8ExternalStreamingStream_Position {
                    chunk_no,
                    pos: Utf8ExternalStreamingStream_StreamPosition {
                        bytes: (*Self::GetChunk(this, chunk_no)).start.bytes.wrapping_add(skip),
                        chars: (*Self::GetChunk(this, chunk_no)).start.chars.wrapping_add(skip),
                        incomplete_char: 0,
                        state: Utf8DfaDecoder::kAccept,
                    },
                };
            } else {
                (*this).current_ =
                    Utf8ExternalStreamingStream_Position { chunk_no, pos: (*Self::GetChunk(this, chunk_no)).start };
                Self::SkipToPosition(this, position);
            }
            return;
        }
        (*this).current_ =
            Utf8ExternalStreamingStream_Position { chunk_no, pos: (*Self::GetChunk(this, chunk_no)).start };
        let mut have_more_data: bool = true;
        let mut found = Self::SkipToPosition(this, position);
        while have_more_data && !found {
            have_more_data = Self::FetchChunk(this);
            found = have_more_data && Self::SkipToPosition(this, position);
        }
    }

    pub unsafe fn FillBuffer(this: *mut Self, position: usize) -> usize {
        (*(this as *mut Utf16CharacterStream)).buffer_cursor_ = &raw mut (*this).base.buffer_ as *const u16;
        (*(this as *mut Utf16CharacterStream)).buffer_end_ = &raw mut (*this).base.buffer_ as *const u16;
        Self::SearchPosition(this, position);
        let mut out_of_data: bool = (*this).current_.chunk_no
            != __Cr_vector_Chunk_c13ac::size((*this).chunks_.op_arrow())
            && (*Self::GetChunk(this, (*this).current_.chunk_no)).length == 0
            && (*this).current_.pos.incomplete_char == 0;
        if out_of_data {
            return 0;
        }
        // Fill the buffer, until we have at least one char (or are out of data).
        // (The embedder might give us 1-byte blocks within a utf-8 char, so we
        //  can't guarantee progress with one chunk. Thus we iterate.)
        while !out_of_data
            && (*(this as *mut Utf16CharacterStream)).buffer_cursor_
                == (*(this as *mut Utf16CharacterStream)).buffer_end_
        {
            // At end of current data, but there might be more? Then fetch it.
            if (*this).current_.chunk_no == __Cr_vector_Chunk_c13ac::size((*this).chunks_.op_arrow()) {
                out_of_data = !Self::FetchChunk(this);
            }
            Self::FillBufferFromCurrentChunk(this);
        }
        rt::ptr_diff(
            (*(this as *mut Utf16CharacterStream)).buffer_end_,
            (*(this as *mut Utf16CharacterStream)).buffer_cursor_,
        ) as usize
    }
}

impl ScannerStream {
    pub unsafe fn For(isolate: *mut Isolate, data: Handle_String_) -> *mut Utf16CharacterStream {
        Self::For_i32(isolate, data, 0, crate::src::objects::string::String_::length(data.op_arrow().op_arrow()) as i32)
    }

    pub unsafe fn For_i32(
        isolate: *mut Isolate,
        mut data: Handle_String_,
        start_pos: i32,
        end_pos: i32,
    ) -> *mut Utf16CharacterStream {
        let _cmp = CmpGEImpl_i32_i32(start_pos, 0);
        rt::check!(_cmp, V8_Fatal, c"start_pos >= 0");
        let _cmp = CmpLEImpl_i32_i32(start_pos, end_pos);
        rt::check!(_cmp, V8_Fatal, c"start_pos <= end_pos");
        let _cmp = CmpLEImpl_i32_u32(end_pos, crate::src::objects::string::String_::length(data.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"end_pos <= data->length()");
        let mut start_offset: usize = 0;
        if IsSlicedString_Tagged_HeapObject(data.op_deref().base) {
            let string = Cast_SlicedString_String__Tagged(data.op_deref(), SourceLocation::CurrentIfDebug());
            start_offset = SlicedString::offset(string.op_arrow()) as usize;
            let mut parent = SlicedString::parent(string.op_arrow());
            if IsThinString_Tagged_HeapObject(parent.base) {
                Tagged_String_::op_assign_InternalizedString(
                    &raw mut parent,
                    ThinString::actual(
                        Cast_ThinString_String__Tagged(parent, SourceLocation::CurrentIfDebug()).op_arrow(),
                    ),
                );
            }
            data = handle_String_(parent, isolate);
        } else {
            data = crate::src::objects::string::String_::Flatten_String__Handle(isolate, data, allocation_type::kYoung);
        }
        if IsExternalOneByteString_Tagged_HeapObject(data.op_deref().base) {
            let p_1 = rt::operator_new(size_of::<BufferedCharacterStream_ExternalStringStream>())
                as *mut BufferedCharacterStream_ExternalStringStream;
            BufferedCharacterStream_ExternalStringStream::ctor_80ee(
                p_1,
                start_pos as usize,
                Cast_5bac(data.op_deref(), SourceLocation::CurrentIfDebug()),
                start_offset,
                end_pos as usize,
            );
            p_1 as *mut Utf16CharacterStream
        } else if IsExternalTwoByteString_Tagged_HeapObject(data.op_deref().base) {
            let p_2 = rt::operator_new(size_of::<UnbufferedCharacterStream_ExternalStringStream>())
                as *mut UnbufferedCharacterStream_ExternalStringStream;
            UnbufferedCharacterStream_ExternalStringStream::ctor_ed4e(
                p_2,
                start_pos as usize,
                Cast_a7d1(data.op_deref(), SourceLocation::CurrentIfDebug()),
                start_offset,
                end_pos as usize,
            );
            p_2 as *mut Utf16CharacterStream
        } else if IsSeqOneByteString_Tagged_HeapObject(data.op_deref().base) {
            let p_3 = rt::operator_new(size_of::<BufferedCharacterStream_OnHeapStream>())
                as *mut BufferedCharacterStream_OnHeapStream;
            BufferedCharacterStream_OnHeapStream::ctor_a1cb(
                p_3,
                start_pos as usize,
                Cast_SeqOneByteString_String__Handle(data, SourceLocation::CurrentIfDebug()),
                start_offset,
                end_pos as usize,
            );
            p_3 as *mut Utf16CharacterStream
        } else if IsSeqTwoByteString_Tagged_HeapObject(data.op_deref().base) {
            let p_4 = rt::operator_new(size_of::<RelocatingCharacterStream>()) as *mut RelocatingCharacterStream;
            RelocatingCharacterStream::ctor_de05(
                p_4,
                isolate,
                start_pos as usize,
                Cast_SeqTwoByteString_String__Handle(data, SourceLocation::CurrentIfDebug()),
                start_offset,
                end_pos as usize,
            );
            p_4 as *mut Utf16CharacterStream
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    pub unsafe fn ForTesting(data: *const i8) -> unique_ptr_Utf16CharacterStream {
        Self::ForTesting_usize(data, rt::strlen(data))
    }

    pub unsafe fn ForTesting_usize(mut data: *const i8, length: usize) -> unique_ptr_Utf16CharacterStream {
        if data.is_null() {
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = ScannerStream_ForTesting_non_null_empty_string.p() as *const i8;
        }
        let p_1 = rt::operator_new(size_of::<BufferedCharacterStream_TestingStream>())
            as *mut BufferedCharacterStream_TestingStream;
        BufferedCharacterStream_TestingStream::ctor_const_u8_ptr_usize(p_1, 0, data as *const u8, length);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

// We don't want to pass in a null pointer into the character stream,
// because then the one-past-the-end pointer is undefined, so instead pass
// through this static array.
pub static ScannerStream_ForTesting_non_null_empty_string: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn ForTesting_u16_ptr(mut data: *const u16, length: usize) -> unique_ptr_Utf16CharacterStream {
        if data.is_null() {
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = ScannerStream_ForTesting_non_null_empty_uint16_t_string.p() as *const u16;
        }
        let p_1 = rt::operator_new(size_of::<UnbufferedCharacterStream_TestingStream>())
            as *mut UnbufferedCharacterStream_TestingStream;
        UnbufferedCharacterStream_TestingStream::ctor_const_u16_ptr_usize(p_1, 0, data, length);
        unique_ptr_Utf16CharacterStream::new_9969(p_1 as *mut Utf16CharacterStream)
    }
}

// We don't want to pass in a null pointer into the character stream,
// because then the one-past-the-end pointer is undefined, so instead pass
// through this static array.
pub static ScannerStream_ForTesting_non_null_empty_uint16_t_string: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn For_ExternalSourceStreamBase_ptr(
        source_stream: *mut ScriptCompiler_ExternalSourceStreamBase,
        encoding: ScriptCompiler_StreamedSource_Encoding,
    ) -> *mut Utf16CharacterStream {
        match encoding {
            ScriptCompiler_StreamedSource::TWO_BYTE => {
                let p_1 = rt::operator_new(size_of::<UnbufferedCharacterStream_ChunkedStream>())
                    as *mut UnbufferedCharacterStream_ChunkedStream;
                UnbufferedCharacterStream_ChunkedStream::ctor_ExternalSourceStream_ptr(
                    p_1,
                    0,
                    source_stream as *mut ScriptCompiler_ExternalSourceStream,
                );
                return p_1 as *mut Utf16CharacterStream;
            }
            ScriptCompiler_StreamedSource::ONE_BYTE => {
                let p_2 = rt::operator_new(size_of::<BufferedCharacterStream_ChunkedStream>())
                    as *mut BufferedCharacterStream_ChunkedStream;
                BufferedCharacterStream_ChunkedStream::ctor_ExternalSourceStream_ptr(
                    p_2,
                    0,
                    source_stream as *mut ScriptCompiler_ExternalSourceStream,
                );
                return p_2 as *mut Utf16CharacterStream;
            }
            ScriptCompiler_StreamedSource::WINDOWS_1252 => {
                let p_3 = rt::operator_new(size_of::<Windows1252CharacterStream>()) as *mut Windows1252CharacterStream;
                Windows1252CharacterStream::ctor_usize(
                    p_3,
                    0,
                    source_stream as *mut ScriptCompiler_ExternalSourceStream,
                );
                return p_3 as *mut Utf16CharacterStream;
            }
            ScriptCompiler_StreamedSource::UTF8 => {
                let p_4 =
                    rt::operator_new(size_of::<Utf8ExternalStreamingStream>()) as *mut Utf8ExternalStreamingStream;
                Utf8ExternalStreamingStream::ctor(p_4, source_stream as *mut ScriptCompiler_ExternalSourceStream);
                return p_4 as *mut Utf16CharacterStream;
            }
            ScriptCompiler_StreamedSource::FLEXIBLE_UTF16 => {
                let p_5 = rt::operator_new(size_of::<FlexibleUnbufferedCharacterStream>())
                    as *mut FlexibleUnbufferedCharacterStream;
                FlexibleUnbufferedCharacterStream::ctor_usize(
                    p_5,
                    0,
                    source_stream as *mut ScriptCompiler_FlexibleExternalSourceStream,
                );
                return p_5 as *mut Utf16CharacterStream;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStream {
    pub _empty: u8,
}

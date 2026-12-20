// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-character-streams.cc, src/parsing/scanner-character-streams.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_primitive::{ExternalStringResourceBase, String};
use crate::include::v8_script::{
    ChunkEncoding, ExternalSourceStream, ExternalSourceStreamBase, FlexibleExternalSourceStream,
    FlexibleExternalSourceStreamChunk, StreamedSourceEncoding,
};
use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::{NewWith3T, UniquePtrArray_2, allocator, default_delete, make_shared_2, shared_ptr, unique_ptr};
use crate::lib::vector::{VectorChunkedStreamChunk, VectorChunkedStreamChunk_2, vector};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_ge, check_le, check_le_2, unreachable, v8_fatal};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::cmp_le_impl_i32_u32;
use crate::src::copies::lib::algorithm::transform_u16;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, handle};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::json::json_stringifier;
use crate::src::json::json_parser::GetChars;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    is_external_one_byte_string_heap_object, is_external_two_byte_string_heap_object,
    is_seq_one_byte_string_heap_object, is_seq_two_byte_string_heap_object, is_sliced_string_heap_object,
    is_thin_string_heap_object,
};
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SeqOneByteString,
    SeqTwoByteString, SlicedString, ThinString,
};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::strings::unicode_decoder::non_ascii_start;
use crate::src::utils::memcopy::copy_chars_u8_u16_2;
use crate::third_party::utf8_decoder::utf8_decoder::{Utf8DfaDecoder, Utf8DfaDecoderState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExternalStringLock {
    /// Not nullptr.
    pub resource: *const ExternalStringResourceBase,
}

#[cfg(not(feature = "libv8.so"))]
impl ScopedExternalStringLock {
    #[inline]
    pub unsafe fn new(string: Tagged<ExternalString>) -> Self {
        let mut this = Self { resource: std::ptr::null::<ExternalStringResourceBase>() };
        if is_external_one_byte_string_heap_object(string.base) {
            this.resource = ExternalOneByteString::resource(
                cast::<Tagged<ExternalString>, Tagged<ExternalOneByteString>, ExternalOneByteString, ExternalString>(
                    string,
                )
                .arrow(),
            ) as *const ExternalStringResourceBase;
        } else {
            this.resource = ExternalTwoByteString::resource(
                cast::<Tagged<ExternalString>, Tagged<ExternalTwoByteString>, ExternalTwoByteString, ExternalString>(
                    string,
                )
                .arrow(),
            ) as *const ExternalStringResourceBase;
        }
        ExternalStringResourceBase::dyn_lock(this.resource);
        this
    }

    /// Copying a lock increases the locking depth.
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { resource: (*other).resource };
        ExternalStringResourceBase::dyn_lock(this.resource);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResourceBase::dyn_unlock((*this).resource); }
}

pub const UTF8_BOM: u32 = 0xFEFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range<Char> {
    pub start: *const Char,
    pub end: *const Char,
}

impl<Char: Copy> Range<Char> {
    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize { rt::ptr_diff((*this).end, (*this).start) as usize }
}

/// A Char stream backed by an on-heap SeqOneByteString or SeqTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapStream<Char, T = SeqOneByteString> {
    pub string: Handle<T>,
    pub start_offset: usize,
    pub length: usize,
    pub _of: std::marker::PhantomData<(Char, T)>,
}

impl<Char: Copy, T: Copy> OnHeapStream<Char, T> {
    #[inline]
    pub unsafe fn new(string: Handle<T>, start_offset: usize, end: usize) -> Self {
        Self { string, start_offset, length: end, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { string: Handle::<T>::new(), start_offset: 0, length: 0, _of: std::marker::PhantomData };
        unreachable!()
    }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(
        this: *mut Self,
        pos: usize,
        stats: *mut RuntimeCallStats,
        no_gc: *mut DisallowGarbageCollection,
    ) -> Range<Char>
    where
        T: GetChars<Char>,
    {
        Range::<Char> {
            start: <T as GetChars<Char>>::get_chars((*this).string.arrow().arrow(), *no_gc)
                .add((*this).start_offset.wrapping_add((*this).length.min(pos))),
            end: <T as GetChars<Char>>::get_chars((*this).string.arrow().arrow(), *no_gc)
                .add((*this).start_offset.wrapping_add((*this).length)),
        }
    }
}

impl OnHeapStream<u16, SeqTwoByteString> {
    pub const CAN_BE_CLONED: bool = false;
}

pub const CAN_ACCESS_HEAP: bool = true;

/// A Char stream backed by an off-heap ExternalOneByteString or
/// ExternalTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringStream<Char> {
    pub lock: ScopedExternalStringLock,
    pub data: *const Char,
    pub length: usize,
}

impl<Char: Copy> ExternalStringStream<Char> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScopedExternalStringLock::destroy(&raw mut (*this).lock); }

    #[inline]
    pub unsafe fn new<T: Copy>(string: Tagged<T>, start_offset: usize, length: usize) -> Self
    where
        T: json_stringifier::GetChars<Char>,
    {
        Self {
            lock: ScopedExternalStringLock::new(<Tagged<ExternalString>>::from_tagged::<T>(string)),
            data: <T as json_stringifier::GetChars<Char>>::get_chars(string.arrow()).add(start_offset),
            length,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            lock: ScopedExternalStringLock::new_copy(&raw const (*other).lock),
            data: (*other).data,
            length: (*other).length,
        }
    }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char> {
        Range::<Char> { start: (*this).data.add((*this).length.min(pos)), end: (*this).data.add((*this).length) }
    }
}

impl ExternalStringStream<u16> {
    pub const CAN_BE_CLONED: bool = true;
}

pub const EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP: bool = false;

impl<Char: Copy> GetDataAt<Char> for ExternalStringStream<Char> {
    #[inline(always)]
    unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char> {
        ExternalStringStream::<Char>::get_data_at(this, pos, stats)
    }
}

/// A Char stream backed by a C array. Testing only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingStream<Char> {
    pub data: *const Char,
    pub length: usize,
}

impl<Char: Copy> TestingStream<Char> {
    #[inline]
    pub unsafe fn new(data: *const Char, length: usize) -> Self { Self { data, length } }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char> {
        Range::<Char> { start: (*this).data.add((*this).length.min(pos)), end: (*this).data.add((*this).length) }
    }
}

impl TestingStream<u16> {
    pub const CAN_BE_CLONED: bool = true;
}

pub const TESTING_STREAM_CAN_ACCESS_HEAP: bool = false;

impl<Char: Copy> GetDataAt<Char> for TestingStream<Char> {
    #[inline(always)]
    unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char> {
        TestingStream::<Char>::get_data_at(this, pos, stats)
    }
}

/// A Char stream backed by multiple source-stream provided off-heap chunks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream<Char> {
    pub vptr: *const rt::Table,
    pub source: *mut ExternalSourceStream,
    pub chunks: shared_ptr<vector<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>>,
    pub _of: std::marker::PhantomData<Char>,
}

impl ChunkedStream<u8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CHUNKED_STREAM_U8_VTABLE);
        <shared_ptr<VectorChunkedStreamChunk>>::destroy(&raw mut (*this).chunks);
    }

    #[inline]
    pub unsafe fn new(source: *mut ExternalSourceStream) -> Self {
        Self {
            vptr: rt::table!(CHUNKED_STREAM_U8_VTABLE),
            source,
            chunks: make_shared_2::<VectorChunkedStreamChunk>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            vptr: rt::table!(CHUNKED_STREAM_U8_VTABLE),
            source: std::ptr::null_mut::<ExternalSourceStream>(),
            chunks: <shared_ptr<VectorChunkedStreamChunk>>::new_copy((*other).chunks),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn process_chunk(this: *mut Self, data: *const u8, mut position: usize, length: usize) {
        // Incoming data has to be aligned to Char size.
        VectorChunkedStreamChunk::emplace_back_usize((*this).chunks.arrow(), &mut { data }, &raw mut position, &mut {
            length
        });
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length = ExternalSourceStream::get_more_data((*this).source, &raw mut data);
        // We can't handle more data than the max string length.
        check_le!(
            length,
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        Self::process_chunk(this, data, position, length);
    }
}

impl ChunkedStream<u16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CHUNKED_STREAM_U16_VTABLE);
        <shared_ptr<VectorChunkedStreamChunk_2>>::destroy(&raw mut (*this).chunks);
    }

    #[inline]
    pub unsafe fn new(source: *mut ExternalSourceStream) -> Self {
        Self {
            vptr: rt::table!(CHUNKED_STREAM_U16_VTABLE),
            source,
            chunks: make_shared_2::<VectorChunkedStreamChunk_2>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            vptr: rt::table!(CHUNKED_STREAM_U16_VTABLE),
            source: std::ptr::null_mut::<ExternalSourceStream>(),
            chunks: <shared_ptr<VectorChunkedStreamChunk_2>>::new_copy((*other).chunks),
            _of: std::marker::PhantomData,
        }
    }

    pub const CAN_BE_CLONED: bool = true;

    #[inline]
    pub unsafe fn process_chunk(this: *mut Self, data: *const u8, mut position: usize, length: usize) {
        // Incoming data has to be aligned to Char size.
        VectorChunkedStreamChunk_2::emplace_back_usize(
            (*this).chunks.arrow(),
            &mut (data as *const u16),
            &raw mut position,
            &mut (length / size_of::<u16>()),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length = ExternalSourceStream::get_more_data((*this).source, &raw mut data);
        // We can't handle more data than the max string length.
        check_le!(
            length / size_of::<u16>(),
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        Self::process_chunk(this, data, position, length);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStreamChunk<Char> {
    pub data: UniquePtrArray_2<[Char; 0], *const Char>,
    /// The logical position of data.
    pub position: usize,
    pub length: usize,
}

impl<Char: Copy> ChunkedStreamChunk<Char> {
    #[inline]
    pub unsafe fn new(data: *const Char, position: usize, length: usize) -> Self {
        Self { data: UniquePtrArray_2::<[Char; 0], *const Char>::with_ptr(data), position, length }
    }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> usize { (*this).position.wrapping_add((*this).length) }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            data: UniquePtrArray_2::<[Char; 0], *const Char>::new_move(&raw mut (*other).data),
            position: (*other).position,
            length: (*other).length,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray_2::<[Char; 0], *const Char>::destroy(&raw mut (*this).data);
    }
}

impl<Char: Copy> ChunkedStream<Char> {
    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char>
    where
        Self: FetchChunk,
    {
        let chunk = Self::find_chunk(this, pos, stats);
        let buffer_end = (*chunk).length;
        let buffer_pos = buffer_end.min(pos.wrapping_sub((*chunk).position));
        Range::<Char> { start: (*chunk).data.get().add(buffer_pos), end: (*chunk).data.get().add(buffer_end) }
    }

    #[inline]
    pub unsafe fn find_chunk(
        this: *mut Self,
        position: usize,
        stats: *mut RuntimeCallStats,
    ) -> *mut ChunkedStreamChunk<Char>
    where
        Self: FetchChunk,
    {
        while vector::<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>::empty((*this).chunks.arrow()) {
            <Self as FetchChunk>::fetch_chunk(this, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position
            >= ChunkedStreamChunk::<Char>::end_position(vector::<
                ChunkedStreamChunk<Char>,
                allocator<ChunkedStreamChunk<Char>>,
            >::back_mut((*this).chunks.arrow()))
            && (*vector::<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>::back_mut(
                (*this).chunks.arrow(),
            ))
            .length
                > 0
        {
            <Self as FetchChunk>::fetch_chunk(
                this,
                ChunkedStreamChunk::<Char>::end_position(vector::<
                    ChunkedStreamChunk<Char>,
                    allocator<ChunkedStreamChunk<Char>>,
                >::back_mut((*this).chunks.arrow())),
                stats,
            );
        }
        // Walk backwards.
        let range = reversed::<
            *mut vector<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>,
            reverse_iterator<__wrap_iter<*mut ChunkedStreamChunk<Char>>>,
            vector<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>,
        >((*this).chunks.deref());
        let mut begin = range.begin();
        let end = range.end();
        while ne_wrap_iter::<*mut ChunkedStreamChunk<Char>>(begin, end) {
            let chunk = begin.deref();
            if (*chunk).position <= position {
                return chunk;
            }
            reverse_iterator::<__wrap_iter<*mut ChunkedStreamChunk<Char>>>::inc_2(&raw mut begin);
        }
        unreachable!()
    }
}

pub const CHUNKED_STREAM_CAN_ACCESS_HEAP: bool = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStreamVtable<Char> {
    pub process_chunk: unsafe fn(*mut ChunkedStream<Char>, *const u8, usize, usize),
    pub _of: std::marker::PhantomData<Char>,
}

pub static CHUNKED_STREAM_U8_VTABLE: rt::Const<(rt::VTable<ChunkedStreamVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChunkedStreamVtable::<u8> {
        process_chunk: ChunkedStream::<u8>::process_chunk,
        _of: std::marker::PhantomData,
    },
},));

pub static CHUNKED_STREAM_U16_VTABLE: rt::Const<(rt::VTable<ChunkedStreamVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ChunkedStreamVtable::<u16> {
            process_chunk: ChunkedStream::<u16>::process_chunk,
            _of: std::marker::PhantomData,
        },
    },));

impl<Char: Copy> GetDataAt<Char> for ChunkedStream<Char>
where
    Self: FetchChunk,
{
    #[inline(always)]
    unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char> {
        ChunkedStream::<Char>::get_data_at(this, pos, stats)
    }
}

impl<Char: Copy> NewWithZone<*mut ChunkedStreamChunk<Char>, (), false, (), (), false> for ChunkedStreamChunk<Char> {
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { ChunkedStreamChunk::<Char>::new_move(other) }
}

impl<Char: Copy> Destroy<(), (), (), 0, 0, 0> for ChunkedStreamChunk<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ChunkedStreamChunk::<Char>::destroy(this) }
}

impl<Char: Copy> NewWith3T<*const Char, usize, usize, (), ()> for ChunkedStreamChunk<Char> {
    #[inline(always)]
    unsafe fn new(data: *const Char, position: usize, length: usize) -> Self {
        ChunkedStreamChunk::<Char>::new(data, position, length)
    }
}

pub trait FetchChunk: Sized {
    unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats);
}

rt::forward!(ChunkedStream<u8> as FetchChunk: fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) = ChunkedStream::<u8>::fetch_chunk);
rt::forward!(ChunkedStream<u16> as FetchChunk: fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) = ChunkedStream::<u16>::fetch_chunk);

/// A Char stream backed by multiple source-stream provided embedder-owned
/// chunks, which can be either 8-bit (ONE_BYTE) or 16-bit (TWO_BYTE)
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleUnbufferedCharacterStream {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start   |    buffer_end
    ///                                         buffer_cursor
    pub buffer_start: *const u16,
    pub buffer_cursor: *const u16,
    pub buffer_end: *const u16,
    pub buffer_pos: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub has_parser_error: bool,
    pub local_buffer: [u16; FlexibleUnbufferedCharacterStream::LOCAL_BUFFER_SIZE],
    pub source: *mut FlexibleExternalSourceStream,
    pub chunks: shared_ptr<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
}

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE);
        <shared_ptr<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>>::destroy(
            &raw mut (*this).chunks,
        );
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, source: *mut FlexibleExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE);
        (*this).source = source;
        (*this).chunks =
            make_shared_2::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>();
        (*this).buffer_pos = pos;
    }

    pub const CAN_BE_CLONED: bool = true;

    pub const CAN_ACCESS_HEAP: bool = false;

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { Self::CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { Self::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos = position;
        let chunk = Self::find_chunk(
            this,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        let offset = position.wrapping_sub(chunk.position);
        if offset >= chunk.length_in_characters {
            (*this).buffer_start = EMPTY_BUFFER.p() as *const u16;
            (*this).buffer_end = EMPTY_BUFFER.p() as *const u16;
            (*this).buffer_cursor = EMPTY_BUFFER.p() as *const u16;
            return false;
        }
        if matches!(chunk.encoding, ChunkEncoding::TwoByte) {
            // Expose the raw 16-bit chunk memory directly
            let data = chunk.data as *const u16;
            (*this).buffer_start = data.add(offset);
            (*this).buffer_end = data.add(chunk.length_in_characters);
            (*this).buffer_cursor = (*this).buffer_start;
        } else {
            // Widen 8-bit characters into the local buffer
            let to_read = Self::LOCAL_BUFFER_SIZE.min(chunk.length_in_characters.wrapping_sub(offset));
            copy_chars_u8_u16_2(&raw mut (*this).local_buffer as *mut u16, chunk.data.add(offset), to_read);
            (*this).buffer_start = &raw mut (*this).local_buffer as *const u16;
            (*this).buffer_end = (&raw mut (*this).local_buffer as *mut u16).add(to_read);
            (*this).buffer_cursor = (*this).buffer_start;
        }
        true
    }
}

pub static EMPTY_BUFFER: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::with_buffer_start(
            std::ptr::null::<u16>(),
            std::ptr::null::<u16>(),
            std::ptr::null::<u16>(),
            Utf16CharacterStream::pos(other as *const Utf16CharacterStream),
        );
        (*this).vptr = rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE);
        (*this).source = (*other).source;
        (*this).chunks = <shared_ptr<
            vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
        >>::new_copy((*other).chunks);
    }

    pub const LOCAL_BUFFER_SIZE: usize = 512;

    #[inline]
    pub unsafe fn find_chunk(
        this: *mut Self,
        position: usize,
        stats: *mut RuntimeCallStats,
    ) -> FlexibleExternalSourceStreamChunk {
        if vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::empty(
            (*this).chunks.arrow(),
        ) {
            Self::fetch_chunk(this, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position
            >= FlexibleExternalSourceStreamChunk::end_position(vector::<
                FlexibleExternalSourceStreamChunk,
                allocator<FlexibleExternalSourceStreamChunk>,
            >::back_mut((*this).chunks.arrow()))
            && (*vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::back_mut(
                (*this).chunks.arrow(),
            ))
            .length_in_characters
                > 0
        {
            Self::fetch_chunk(
                this,
                FlexibleExternalSourceStreamChunk::end_position(vector::<
                    FlexibleExternalSourceStreamChunk,
                    allocator<FlexibleExternalSourceStreamChunk>,
                >::back_mut((*this).chunks.arrow())),
                stats,
            );
        }
        // Walk backwards.
        let range = reversed::<
            *mut vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
            reverse_iterator<__wrap_iter<*mut FlexibleExternalSourceStreamChunk>>,
            vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
        >((*this).chunks.deref());
        let mut begin = range.begin();
        let end = range.end();
        while ne_wrap_iter::<*mut FlexibleExternalSourceStreamChunk>(begin, end) {
            let chunk = begin.deref();
            if (*chunk).position <= position {
                return *chunk;
            }
            reverse_iterator::<__wrap_iter<*mut FlexibleExternalSourceStreamChunk>>::inc_2(&raw mut begin);
        }
        unreachable!()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk = FlexibleExternalSourceStream::get_next_chunk((*this).source);
        check_le!(
            chunk.length_in_characters,
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"chunk.length_in_characters <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::emplace_back_move(
            (*this).chunks.arrow(),
            &raw mut chunk,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleUnbufferedCharacterStreamVtable {
    pub destroy: unsafe fn(*mut FlexibleUnbufferedCharacterStream),
    pub delete: unsafe fn(*mut FlexibleUnbufferedCharacterStream),
    pub can_be_cloned: unsafe fn(*const FlexibleUnbufferedCharacterStream) -> bool,
    pub clone: unsafe fn(
        *const FlexibleUnbufferedCharacterStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const FlexibleUnbufferedCharacterStream) -> bool,
    pub read_block: unsafe fn(*mut FlexibleUnbufferedCharacterStream, usize) -> bool,
}

pub static FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE: rt::Const<(
    rt::VTable<FlexibleUnbufferedCharacterStreamVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FlexibleUnbufferedCharacterStreamVtable {
        destroy: FlexibleUnbufferedCharacterStream::destroy,
        delete: |p0| unsafe {
            FlexibleUnbufferedCharacterStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: FlexibleUnbufferedCharacterStream::can_be_cloned,
        clone: FlexibleUnbufferedCharacterStream::clone,
        can_access_heap: FlexibleUnbufferedCharacterStream::can_access_heap,
        read_block: FlexibleUnbufferedCharacterStream::read_block,
    },
},));

/// Provides a buffered utf-16 view on the bytes from the underlying ByteStream.
/// Chars are buffered if either the underlying stream isn't utf-16 or the
/// underlying utf-16 stream might move (is on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream<T> {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start   |    buffer_end
    ///                                         buffer_cursor
    pub buffer_start: *const u16,
    pub buffer_cursor: *const u16,
    pub buffer_end: *const u16,
    pub buffer_pos: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub has_parser_error: bool,
    pub buffer: [u16; BUFFER_SIZE],
    pub byte_stream: T,
}

impl BufferedCharacterStream<ChunkedStream<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        ChunkedStream::<u8>::destroy(&raw mut (*this).byte_stream);
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: *mut ExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        (*this).byte_stream = ChunkedStream::<u8>::new(args);
        (*this).buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(Self::can_be_cloned(this), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    pub unsafe fn read_block_by_pointer(this: *mut Self, position: usize) -> bool { Self::read_block(this, position) }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { CHUNKED_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        (*this).byte_stream = ChunkedStream::<u8>::new_copy(&raw const (*other).byte_stream);
    }
}

impl BufferedCharacterStream<ExternalStringStream<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        ExternalStringStream::<u8>::destroy(&raw mut (*this).byte_stream);
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: usize,
        args: Tagged<ExternalOneByteString>,
        args_2: usize,
        args_3: usize,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        (*this).byte_stream = ExternalStringStream::<u8>::new::<ExternalOneByteString>(args, args_2, args_3);
        (*this).buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ExternalStringStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(Self::can_be_cloned(this), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    pub unsafe fn read_block_by_pointer(this: *mut Self, position: usize) -> bool { Self::read_block(this, position) }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        (*this).byte_stream = ExternalStringStream::<u8>::new_copy(&raw const (*other).byte_stream);
    }
}

impl BufferedCharacterStream<OnHeapStream<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: Handle<SeqOneByteString>, args_2: usize, args_3: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE);
        (*this).byte_stream = <OnHeapStream<u8>>::new(args, args_2, args_3);
        (*this).buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(Self::can_be_cloned(this), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block_on_heap_stream(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos = position;
        (*this).buffer_start = &raw const (*this).buffer[0];
        (*this).buffer_cursor = (*this).buffer_start;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = <OnHeapStream<u8>>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range::<u8>::length(&raw mut range) == 0 {
            (*this).buffer_end = (*this).buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(Range::<u8>::length(&raw mut range));
        copy_chars_u8_u16_2(&raw mut (*this).buffer as *mut u16, range.start, length);
        (*this).buffer_end = (&raw mut (*this).buffer as *mut u16).add(length);
        true
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE);
        (*this).byte_stream = <OnHeapStream<u8>>::new_copy(&raw const (*other).byte_stream);
    }
}

impl BufferedCharacterStream<TestingStream<u8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: *const u8, args_2: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE);
        (*this).byte_stream = TestingStream::<u8>::new(args, args_2);
        (*this).buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { TestingStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(Self::can_be_cloned(this), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    pub unsafe fn read_block_by_pointer(this: *mut Self, position: usize) -> bool { Self::read_block(this, position) }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { TESTING_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE);
        (*this).byte_stream = (*other).byte_stream;
    }
}

impl<T: Copy> BufferedCharacterStream<T> {
    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool
    where
        T: GetDataAt<u8>,
    {
        (*this).buffer_pos = position;
        (*this).buffer_start = &raw const (*this).buffer[0];
        (*this).buffer_cursor = (*this).buffer_start;
        let mut range = <T as GetDataAt<u8>>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        if Range::<u8>::length(&raw mut range) == 0 {
            (*this).buffer_end = (*this).buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(Range::<u8>::length(&raw mut range));
        copy_chars_u8_u16_2(&raw mut (*this).buffer as *mut u16, range.start, length);
        (*this).buffer_end = (&raw mut (*this).buffer as *mut u16).add(length);
        true
    }
}

pub const BUFFER_SIZE: usize = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStreamVtable<T> {
    pub destroy: unsafe fn(*mut BufferedCharacterStream<T>),
    pub delete: unsafe fn(*mut BufferedCharacterStream<T>),
    pub can_be_cloned: unsafe fn(*const BufferedCharacterStream<T>) -> bool,
    pub clone: unsafe fn(
        *const BufferedCharacterStream<T>,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const BufferedCharacterStream<T>) -> bool,
    pub read_block: unsafe fn(*mut BufferedCharacterStream<T>, usize) -> bool,
}

pub static BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<ChunkedStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStreamVtable::<ChunkedStream<u8>> {
        destroy: BufferedCharacterStream::<ChunkedStream<u8>>::destroy,
        delete: |p0| unsafe {
            BufferedCharacterStream::<ChunkedStream<u8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream::<ChunkedStream<u8>>::can_be_cloned,
        clone: BufferedCharacterStream::<ChunkedStream<u8>>::clone,
        can_access_heap: BufferedCharacterStream::<ChunkedStream<u8>>::can_access_heap,
        read_block: BufferedCharacterStream::<ChunkedStream<u8>>::read_block_by_pointer,
    },
},));

pub static BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<ExternalStringStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStreamVtable::<ExternalStringStream<u8>> {
        destroy: BufferedCharacterStream::<ExternalStringStream<u8>>::destroy,
        delete: |p0| unsafe {
            BufferedCharacterStream::<ExternalStringStream<u8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream::<ExternalStringStream<u8>>::can_be_cloned,
        clone: BufferedCharacterStream::<ExternalStringStream<u8>>::clone,
        can_access_heap: BufferedCharacterStream::<ExternalStringStream<u8>>::can_access_heap,
        read_block: BufferedCharacterStream::<ExternalStringStream<u8>>::read_block_by_pointer,
    },
},));

pub static BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<OnHeapStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStreamVtable::<OnHeapStream<u8>> {
        destroy: BufferedCharacterStream::<OnHeapStream<u8>>::destroy,
        delete: |p0| unsafe {
            BufferedCharacterStream::<OnHeapStream<u8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream::<OnHeapStream<u8>>::can_be_cloned,
        clone: BufferedCharacterStream::<OnHeapStream<u8>>::clone,
        can_access_heap: BufferedCharacterStream::<OnHeapStream<u8>>::can_access_heap,
        read_block: BufferedCharacterStream::<OnHeapStream<u8>>::read_block_on_heap_stream,
    },
},));

pub static BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<TestingStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BufferedCharacterStreamVtable::<TestingStream<u8>> {
        destroy: BufferedCharacterStream::<TestingStream<u8>>::destroy,
        delete: |p0| unsafe {
            BufferedCharacterStream::<TestingStream<u8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: BufferedCharacterStream::<TestingStream<u8>>::can_be_cloned,
        clone: BufferedCharacterStream::<TestingStream<u8>>::clone,
        can_access_heap: BufferedCharacterStream::<TestingStream<u8>>::can_access_heap,
        read_block: BufferedCharacterStream::<TestingStream<u8>>::read_block_by_pointer,
    },
},));

pub trait GetDataAt<Char>: Sized {
    unsafe fn get_data_at(this: *mut Self, pos: usize, stats: *mut RuntimeCallStats) -> Range<Char>;
}

/// Provides an unbuffered utf-16 view on the bytes from the underlying
/// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream<T> {
    pub base: Utf16CharacterStream,
    pub byte_stream: T,
}

impl UnbufferedCharacterStream<ChunkedStream<u16>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        ChunkedStream::<u16>::destroy(&raw mut (*this).byte_stream);
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: *mut ExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        (*this).byte_stream = ChunkedStream::<u16>::new(args);
        (*this).base.buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { CHUNKED_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        )
            as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos = position;
        let mut range = ChunkedStream::<u16>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        if Range::<u16>::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            (*this).base.buffer_start = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p() as *const u16;
            (*this).base.buffer_end = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p() as *const u16;
            (*this).base.buffer_cursor = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start = range.start;
        (*this).base.buffer_end = range.end;
        (*this).base.buffer_cursor = (*this).base.buffer_start;
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream: ChunkedStream::<u16>::new_copy(&raw const (*other).byte_stream),
        };
        this.base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE);
        this
    }
}

impl UnbufferedCharacterStream<ExternalStringStream<u16>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        ExternalStringStream::<u16>::destroy(&raw mut (*this).byte_stream);
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: usize,
        args: Tagged<ExternalTwoByteString>,
        args_2: usize,
        args_3: usize,
    ) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        (*this).byte_stream = ExternalStringStream::<u16>::new::<ExternalTwoByteString>(args, args_2, args_3);
        (*this).base.buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ExternalStringStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        )
            as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos = position;
        let mut range = ExternalStringStream::<u16>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        if Range::<u16>::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            (*this).base.buffer_start = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p() as *const u16;
            (*this).base.buffer_end = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p() as *const u16;
            (*this).base.buffer_cursor = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start = range.start;
        (*this).base.buffer_end = range.end;
        (*this).base.buffer_cursor = (*this).base.buffer_start;
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream: ExternalStringStream::<u16>::new_copy(&raw const (*other).byte_stream),
        };
        this.base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE);
        this
    }
}

impl UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: Handle<SeqTwoByteString>, args_2: usize, args_3: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE);
        (*this).byte_stream = OnHeapStream::<u16, SeqTwoByteString>::new(args, args_2, args_3);
        (*this).base.buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        )
            as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let mut range = OnHeapStream::<u16, SeqTwoByteString>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if Range::<u16>::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            (*this).base.buffer_start = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p() as *const u16;
            (*this).base.buffer_end = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p() as *const u16;
            (*this).base.buffer_cursor = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start = range.start;
        (*this).base.buffer_end = range.end;
        (*this).base.buffer_cursor = (*this).base.buffer_start;
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream: OnHeapStream::<u16, SeqTwoByteString>::new_copy(&raw const (*other).byte_stream),
        };
        this.base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE);
        this
    }
}

impl UnbufferedCharacterStream<TestingStream<u16>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, args: *const u16, args_2: usize) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE);
        (*this).byte_stream = TestingStream::<u16>::new(args, args_2);
        (*this).base.buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { TESTING_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { TestingStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_copy(this),
        )
            as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).base.buffer_pos = position;
        let mut range = TestingStream::<u16>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        if Range::<u16>::length(&raw mut range) == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            (*this).base.buffer_start = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p() as *const u16;
            (*this).base.buffer_end = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p() as *const u16;
            (*this).base.buffer_cursor = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p() as *const u16;
            return false;
        }
        (*this).base.buffer_start = range.start;
        (*this).base.buffer_end = range.end;
        (*this).base.buffer_cursor = (*this).base.buffer_start;
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self { base: Utf16CharacterStream::new(), byte_stream: (*other).byte_stream };
        this.base.vptr = rt::table!(UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE);
        this
    }
}

/// We should not set the buffer pointers to nullptr to avoid undefined
/// behavior, for example when incrementing buffer_cursor. So instead use
/// this static array.
pub static READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStreamVtable<T> {
    pub destroy: unsafe fn(*mut UnbufferedCharacterStream<T>),
    pub delete: unsafe fn(*mut UnbufferedCharacterStream<T>),
    pub can_be_cloned: unsafe fn(*const UnbufferedCharacterStream<T>) -> bool,
    pub clone: unsafe fn(
        *const UnbufferedCharacterStream<T>,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const UnbufferedCharacterStream<T>) -> bool,
    pub read_block: unsafe fn(*mut UnbufferedCharacterStream<T>, usize) -> bool,
}

pub static UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<ChunkedStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<ChunkedStream<u16>> {
        destroy: UnbufferedCharacterStream::<ChunkedStream<u16>>::destroy,
        delete: |p0| unsafe {
            UnbufferedCharacterStream::<ChunkedStream<u16>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream::<ChunkedStream<u16>>::can_be_cloned,
        clone: UnbufferedCharacterStream::<ChunkedStream<u16>>::clone,
        can_access_heap: UnbufferedCharacterStream::<ChunkedStream<u16>>::can_access_heap,
        read_block: UnbufferedCharacterStream::<ChunkedStream<u16>>::read_block,
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<ExternalStringStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<ExternalStringStream<u16>> {
        destroy: UnbufferedCharacterStream::<ExternalStringStream<u16>>::destroy,
        delete: |p0| unsafe {
            UnbufferedCharacterStream::<ExternalStringStream<u16>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream::<ExternalStringStream<u16>>::can_be_cloned,
        clone: UnbufferedCharacterStream::<ExternalStringStream<u16>>::clone,
        can_access_heap: UnbufferedCharacterStream::<ExternalStringStream<u16>>::can_access_heap,
        read_block: UnbufferedCharacterStream::<ExternalStringStream<u16>>::read_block,
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<OnHeapStream<u16, SeqTwoByteString>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<OnHeapStream<u16, SeqTwoByteString>> {
        destroy: UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy,
        delete: |p0| unsafe {
            UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::can_be_cloned,
        clone: UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::clone,
        can_access_heap: UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::can_access_heap,
        read_block: UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::read_block,
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<TestingStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<TestingStream<u16>> {
        destroy: UnbufferedCharacterStream::<TestingStream<u16>>::destroy,
        delete: |p0| unsafe {
            UnbufferedCharacterStream::<TestingStream<u16>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        can_be_cloned: UnbufferedCharacterStream::<TestingStream<u16>>::can_be_cloned,
        clone: UnbufferedCharacterStream::<TestingStream<u16>>::clone,
        can_access_heap: UnbufferedCharacterStream::<TestingStream<u16>>::can_access_heap,
        read_block: UnbufferedCharacterStream::<TestingStream<u16>>::read_block,
    },
},));

/// Provides an unbuffered utf-16 view on the bytes from the underlying
/// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatingCharacterStream {
    pub base: UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
    pub isolate: *mut Isolate,
}

impl RelocatingCharacterStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        pos: usize,
        args: Handle<SeqTwoByteString>,
        args_2: usize,
        args_3: usize,
    ) {
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::construct(
            this as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
            pos,
            args,
            args_2,
            args_3,
        );
        (*this).base.base.vptr = rt::table!(RELOCATING_CHARACTER_STREAM_VTABLE);
        (*this).isolate = isolate;
        LocalHeap::add_gc_epilogue_callback(
            Isolate::main_thread_local_heap(isolate),
            Some(Self::update_buffer_pointers_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap((*this).isolate),
            Some(Self::update_buffer_pointers_callback),
            this as *mut rt::c_void,
        );
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy(
            this as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
        );
    }

    #[inline]
    pub unsafe fn update_buffer_pointers_callback(stream: *mut rt::c_void) {
        Self::update_buffer_pointers(stream as *mut Self);
    }

    #[inline]
    pub unsafe fn update_buffer_pointers(this: *mut Self) {
        let mut no_gc = DisallowGarbageCollection::new();
        let range = OnHeapStream::<u16, SeqTwoByteString>::get_data_at(
            &raw mut (*this).base.byte_stream,
            (*this).base.base.buffer_pos,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
            &raw mut no_gc,
        );
        if range.start != (*this).base.base.buffer_start {
            (*this).base.base.buffer_cursor =
                range.start.offset(rt::ptr_diff((*this).base.base.buffer_cursor, (*this).base.base.buffer_start));
            (*this).base.base.buffer_start = range.start;
            (*this).base.base.buffer_end = range.end;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatingCharacterStreamVtable {
    pub destroy: unsafe fn(*mut RelocatingCharacterStream),
    pub delete: unsafe fn(*mut RelocatingCharacterStream),
    pub can_be_cloned: unsafe fn(*const RelocatingCharacterStream) -> bool,
    pub clone: unsafe fn(
        *const RelocatingCharacterStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const RelocatingCharacterStream) -> bool,
    pub read_block: unsafe fn(*mut RelocatingCharacterStream, usize) -> bool,
}

pub static RELOCATING_CHARACTER_STREAM_VTABLE: rt::Const<(rt::VTable<RelocatingCharacterStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RelocatingCharacterStreamVtable {
            destroy: RelocatingCharacterStream::destroy,
            delete: |p0| unsafe {
                RelocatingCharacterStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| unsafe {
                UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::can_be_cloned(
                    p0 as *const UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
                )
            },
            clone: |p0| unsafe {
                UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::clone(
                    p0 as *const UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
                )
            },
            can_access_heap: |p0| unsafe {
                UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::can_access_heap(
                    p0 as *const UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
                )
            },
            read_block: |p0, p1| unsafe {
                UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::read_block(
                    p0 as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
                    p1,
                )
            },
        },
    },));

/// ----------------------------------------------------------------------------
/// BufferedUtf16CharacterStreams
///
/// A buffered character stream based on a random access character
/// source (read_block can be called with pos() pointing to any position,
/// even positions before the current).
///
/// TODO(verwaest): Remove together with Utf8 external streaming streams.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedUtf16CharacterStream {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start   |    buffer_end
    ///                                         buffer_cursor
    pub buffer_start: *const u16,
    pub buffer_cursor: *const u16,
    pub buffer_end: *const u16,
    pub buffer_pos: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub has_parser_error: bool,
    /// Fixed sized buffer that this class reads from.
    /// The base class' buffer_start should always point to buffer.
    pub buffer: [u16; BufferedUtf16CharacterStream::BUFFER_SIZE],
}

impl BufferedUtf16CharacterStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream); }

    pub const BUFFER_SIZE: usize = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedUtf16CharacterStreamVtable {
    pub destroy: unsafe fn(*mut BufferedUtf16CharacterStream),
    pub delete: unsafe fn(*mut BufferedUtf16CharacterStream),
    pub can_be_cloned: unsafe fn(*const BufferedUtf16CharacterStream) -> bool,
    pub clone: unsafe fn(
        *const BufferedUtf16CharacterStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const BufferedUtf16CharacterStream) -> bool,
    pub read_block: unsafe fn(*mut BufferedUtf16CharacterStream, usize) -> bool,
    pub fill_buffer: unsafe fn(*mut BufferedUtf16CharacterStream, usize) -> usize,
}

pub static BUFFERED_UTF16_CHARACTER_STREAM_VTABLE: rt::Const<(rt::VTable<BufferedUtf16CharacterStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BufferedUtf16CharacterStreamVtable {
            destroy: BufferedUtf16CharacterStream::destroy,
            delete: |p0| unsafe {
                BufferedUtf16CharacterStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            read_block: BufferedUtf16CharacterStream::read_block,
            fill_buffer: |p0, p1| rt::pure_virtual(),
        },
    },));

impl BufferedUtf16CharacterStream {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = rt::table!(BUFFERED_UTF16_CHARACTER_STREAM_VTABLE);
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::with_buffer_start(
            &raw mut (*this).buffer as *const u16,
            &raw mut (*this).buffer as *const u16,
            &raw mut (*this).buffer as *const u16,
            0,
        );
        (*this).vptr = rt::table!(BUFFERED_UTF16_CHARACTER_STREAM_VTABLE);
    }

    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos = position;
        (*this).buffer_cursor = &raw mut (*this).buffer as *const u16;
        (*this).buffer_end = (&raw mut (*this).buffer as *mut u16)
            .add(Utf8ExternalStreamingStream::fill_buffer(this as *mut Utf8ExternalStreamingStream, position));
        (*this).buffer_cursor < (*this).buffer_end
    }
}

// ----------------------------------------------------------------------------
// Windows1252CharacterStream - chunked streaming of windows-1252 data.
//
// Similar to BufferedCharacterStream, but does the translation of
// windows-1252 that are incompatible with their latin-1 equivalents.

pub static WINDOWS1252_TO_UC16: rt::Const<[u16; 256]> = rt::Const::new([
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
pub struct Windows1252CharacterStream {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start   |    buffer_end
    ///                                         buffer_cursor
    pub buffer_start: *const u16,
    pub buffer_cursor: *const u16,
    pub buffer_end: *const u16,
    pub buffer_pos: usize,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub has_parser_error: bool,
    pub buffer: [u16; Windows1252CharacterStream::BUFFER_SIZE],
    pub byte_stream: ChunkedStream<u8>,
}

impl Windows1252CharacterStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ChunkedStream::<u8>::destroy(&raw mut (*this).byte_stream);
        Utf16CharacterStream::destroy(this as *mut Utf16CharacterStream);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: usize, source_stream: *mut ExternalSourceStream) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(WINDOWS1252_CHARACTER_STREAM_VTABLE);
        (*this).byte_stream = ChunkedStream::<u8>::new(source_stream);
        (*this).buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { ChunkedStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(Self::can_be_cloned(this), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }

    #[inline]
    pub unsafe fn read_block(this: *mut Self, position: usize) -> bool {
        (*this).buffer_pos = position;
        (*this).buffer_start = &raw const (*this).buffer[0];
        (*this).buffer_cursor = (*this).buffer_start;
        let mut range = ChunkedStream::<u8>::get_data_at(
            &raw mut (*this).byte_stream,
            position,
            Utf16CharacterStream::runtime_call_stats(this as *const Utf16CharacterStream),
        );
        if Range::<u8>::length(&raw mut range) == 0 {
            (*this).buffer_end = (*this).buffer_start;
            return false;
        }
        let length = Self::BUFFER_SIZE.min(Range::<u8>::length(&raw mut range));
        transform_u16(range.start, range.start.add(length), &raw mut (*this).buffer[0], |c: u8| {
            *(WINDOWS1252_TO_UC16.p() as *const u16).offset(c as isize)
        });
        (*this).buffer_end = (&raw mut (*this).buffer as *mut u16).add(length);
        true
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { CHUNKED_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut Utf16CharacterStream) = Utf16CharacterStream::new();
        (*this).vptr = rt::table!(WINDOWS1252_CHARACTER_STREAM_VTABLE);
        (*this).byte_stream = ChunkedStream::<u8>::new_copy(&raw const (*other).byte_stream);
    }

    pub const BUFFER_SIZE: usize = 512;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Windows1252CharacterStreamVtable {
    pub destroy: unsafe fn(*mut Windows1252CharacterStream),
    pub delete: unsafe fn(*mut Windows1252CharacterStream),
    pub can_be_cloned: unsafe fn(*const Windows1252CharacterStream) -> bool,
    pub clone: unsafe fn(
        *const Windows1252CharacterStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const Windows1252CharacterStream) -> bool,
    pub read_block: unsafe fn(*mut Windows1252CharacterStream, usize) -> bool,
}

pub static WINDOWS1252_CHARACTER_STREAM_VTABLE: rt::Const<(rt::VTable<Windows1252CharacterStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Windows1252CharacterStreamVtable {
            destroy: Windows1252CharacterStream::destroy,
            delete: |p0| unsafe {
                Windows1252CharacterStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: Windows1252CharacterStream::can_be_cloned,
            clone: Windows1252CharacterStream::clone,
            can_access_heap: Windows1252CharacterStream::can_access_heap,
            read_block: Windows1252CharacterStream::read_block,
        },
    },));

// ----------------------------------------------------------------------------
// Utf8ExternalStreamingStream - chunked streaming of Utf-8 data.
//
// This implementation is fairly complex, since data arrives in chunks which
// may 'cut' arbitrarily into utf-8 characters. Also, seeking to a given
// character position is tricky because the byte position cannot be derived
// from the character position.
//
// TODO(verwaest): Decode utf8 chunks into utf16 chunks on the blink side
// instead so we don't need to buffer.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStream {
    pub base: BufferedUtf16CharacterStream,
    pub chunks: shared_ptr<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>,
    pub current: Utf8ExternalStreamingStreamPosition,
    pub source_stream: *mut ExternalSourceStream,
}

/// A position within the data stream. It stores:
/// - The 'physical' position (# of bytes in the stream),
/// - the 'logical' position (# of ucs-2 characters, also within the stream),
/// - a possibly incomplete utf-8 char at the current 'physical' position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamPosition {
    pub bytes: usize,
    pub chars: usize,
    pub incomplete_char: u32,
    pub state: Utf8DfaDecoderState,
}

/// Position contains a StreamPosition and the index of the chunk the position
/// points into. (The chunk_no could be derived from pos, but that'd be
/// an expensive search through all chunks.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStreamPosition {
    pub chunk_no: usize,
    pub pos: StreamPosition,
}

/// A chunk in the list of chunks, containing:
/// - The chunk data (data pointer and length), and
/// - the position at the first byte of the chunk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStreamChunk {
    pub data: UniquePtrArray_2<[u8; 0], *const u8>,
    pub length: usize,
    pub start: StreamPosition,
}

impl Utf8ExternalStreamingStreamChunk {
    #[inline]
    pub unsafe fn new(data: *const u8, length: usize, start: StreamPosition) -> Self {
        Self { data: UniquePtrArray_2::<[u8; 0], *const u8>::with_ptr(data), length, start }
    }
}

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, source_stream: *mut ExternalSourceStream) {
        BufferedUtf16CharacterStream::construct(this as *mut BufferedUtf16CharacterStream);
        (*this).base.vptr = rt::table!(UTF8_EXTERNAL_STREAMING_STREAM_VTABLE);
        (*this).chunks =
            make_shared_2::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>();
        (*this).current = Utf8ExternalStreamingStreamPosition {
            chunk_no: 0,
            pos: StreamPosition { bytes: 0, chars: 0, incomplete_char: 0, state: Utf8DfaDecoder::ACCEPT },
        };
        (*this).source_stream = source_stream;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>>::destroy(
            &raw mut (*this).chunks,
        );
        BufferedUtf16CharacterStream::destroy(this as *mut BufferedUtf16CharacterStream);
    }

    #[inline]
    pub unsafe fn can_access_heap(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn can_be_cloned(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_copy(p, this);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }
}

impl Utf8ExternalStreamingStreamChunk {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            data: UniquePtrArray_2::<[u8; 0], *const u8>::new_move(&raw mut (*other).data),
            length: (*other).length,
            start: (*other).start,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray_2::<[u8; 0], *const u8>::destroy(&raw mut (*this).data); }
}

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, source_stream: *const Self) {
        BufferedUtf16CharacterStream::construct(this as *mut BufferedUtf16CharacterStream);
        (*this).base.vptr = rt::table!(UTF8_EXTERNAL_STREAMING_STREAM_VTABLE);
        (*this).chunks = <shared_ptr<
            vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>,
        >>::new_copy((*source_stream).chunks);
        (*this).current = Utf8ExternalStreamingStreamPosition {
            chunk_no: 0,
            pos: StreamPosition { bytes: 0, chars: 0, incomplete_char: 0, state: Utf8DfaDecoder::ACCEPT },
        };
        (*this).source_stream = std::ptr::null_mut::<ExternalSourceStream>();
    }

    #[inline]
    pub unsafe fn get_chunk(this: *mut Self, chunk_no: usize) -> *mut Utf8ExternalStreamingStreamChunk {
        vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::index_mut(
            (*this).chunks.deref(),
            chunk_no,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8ExternalStreamingStreamVtable {
    pub destroy: unsafe fn(*mut Utf8ExternalStreamingStream),
    pub delete: unsafe fn(*mut Utf8ExternalStreamingStream),
    pub can_be_cloned: unsafe fn(*const Utf8ExternalStreamingStream) -> bool,
    pub clone: unsafe fn(
        *const Utf8ExternalStreamingStream,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub can_access_heap: unsafe fn(*const Utf8ExternalStreamingStream) -> bool,
    pub read_block: unsafe fn(*mut Utf8ExternalStreamingStream, usize) -> bool,
    pub fill_buffer: unsafe fn(*mut Utf8ExternalStreamingStream, usize) -> usize,
}

pub static UTF8_EXTERNAL_STREAMING_STREAM_VTABLE: rt::Const<(rt::VTable<Utf8ExternalStreamingStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Utf8ExternalStreamingStreamVtable {
            destroy: Utf8ExternalStreamingStream::destroy,
            delete: |p0| unsafe {
                Utf8ExternalStreamingStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: Utf8ExternalStreamingStream::can_be_cloned,
            clone: Utf8ExternalStreamingStream::clone,
            can_access_heap: Utf8ExternalStreamingStream::can_access_heap,
            read_block: |p0, p1| unsafe {
                BufferedUtf16CharacterStream::read_block(p0 as *mut BufferedUtf16CharacterStream, p1)
            },
            fill_buffer: Utf8ExternalStreamingStream::fill_buffer,
        },
    },));

rt::forward!(Utf8ExternalStreamingStreamChunk as NewWithZone<*mut Utf8ExternalStreamingStreamChunk, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Utf8ExternalStreamingStreamChunk as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Utf8ExternalStreamingStream {
    /// Within the current chunk, skip forward from current towards position.
    pub unsafe fn skip_to_position(this: *mut Self, position: usize) -> bool {
        // Already there? Then return immediately.
        if (*this).current.pos.chars == position {
            return true;
        }
        let chunk = Self::get_chunk(this, (*this).current.chunk_no) as *const Utf8ExternalStreamingStreamChunk;
        let mut state = (*chunk).start.state;
        let mut incomplete_char = (*chunk).start.incomplete_char;
        let it = (*this).current.pos.bytes.wrapping_sub((*chunk).start.bytes);
        let mut cursor = (*chunk).data.get().add(it);
        let end = (*chunk).data.get().add((*chunk).length);
        let mut chars = (*this).current.pos.chars;
        if (*this).current.pos.bytes < 3 && chars == 0 {
            while cursor < end {
                let t = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
                if t == Utf8::INCOMPLETE {
                    continue;
                }
                if t != UTF8_BOM {
                    chars = chars.wrapping_add(1);
                    if t > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                        chars = chars.wrapping_add(1);
                    }
                }
                break;
            }
        }
        while cursor < end && chars < position {
            let t = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
            if t != Utf8::INCOMPLETE {
                chars = chars.wrapping_add(1);
                if t > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    chars = chars.wrapping_add(1);
                }
            }
        }
        (*this).current.pos.bytes =
            (*chunk).start.bytes.wrapping_add(rt::ptr_diff(cursor, (*chunk).data.get()) as usize);
        (*this).current.pos.chars = chars;
        (*this).current.pos.incomplete_char = incomplete_char;
        (*this).current.pos.state = state;
        (*this).current.chunk_no = (*this).current.chunk_no.wrapping_add((cursor == end) as usize);
        (*this).current.pos.chars == position
    }

    /// Within the current chunk, fill the buffer (while it has capacity).
    pub unsafe fn fill_buffer_from_current_chunk(this: *mut Self) {
        let chunk = Self::get_chunk(this, (*this).current.chunk_no) as *const Utf8ExternalStreamingStreamChunk;
        // The buffer is writable, but buffer*_ members are const. So we get a
        // non-const pointer into buffer that points to the same char as buffer_end.
        let mut output_cursor = (&raw mut (*this).base.buffer as *mut u16).offset(rt::ptr_diff(
            (*(this as *mut Utf16CharacterStream)).buffer_end,
            (*(this as *mut Utf16CharacterStream)).buffer_start,
        ));
        let mut state = (*this).current.pos.state;
        let mut incomplete_char = (*this).current.pos.incomplete_char;
        // If the current chunk is the last (empty) chunk we'll have to process
        // any left-over, partial characters.
        if (*chunk).length == 0 {
            let t = Utf8::value_of_incremental_finish(&raw mut state);
            if t != Utf8::BUFFER_EMPTY {
                *output_cursor = t as u16;
                (*(this as *mut Utf16CharacterStream)).buffer_end =
                    (*(this as *mut Utf16CharacterStream)).buffer_end.add(1);
                (*this).current.pos.chars = (*this).current.pos.chars.wrapping_add(1);
                (*this).current.pos.incomplete_char = 0;
                (*this).current.pos.state = state;
            }
            return;
        }
        let it = (*this).current.pos.bytes.wrapping_sub((*chunk).start.bytes);
        let mut cursor = (*chunk).data.get().add(it);
        let end = (*chunk).data.get().add((*chunk).length);
        // Deal with possible BOM.
        if (*this).current.pos.bytes < 3 && (*this).current.pos.chars == 0 {
            while cursor < end {
                let t = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
                if t < UTF8_BOM {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v = t as u16; // The most frequent case.
                } else if t == Utf8::INCOMPLETE {
                    continue;
                } else if t == UTF8_BOM {
                    // BOM detected at beginning of the stream. Don't copy it.
                } else if t <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v = t as u16;
                } else {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v = Utf16::lead_surrogate(t);
                    let v_2 = output_cursor;
                    output_cursor = v_2.add(1);
                    *v_2 = Utf16::trail_surrogate(t);
                }
                break;
            }
        }
        let max_buffer_end =
            (*(this as *mut Utf16CharacterStream)).buffer_start.add(BufferedUtf16CharacterStream::BUFFER_SIZE);
        while cursor < end && (output_cursor.add(1) as *const u16) < max_buffer_end {
            let t = Utf8::value_of_incremental(&raw mut cursor, &raw mut state, &raw mut incomplete_char);
            if t <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                let v = output_cursor;
                output_cursor = v.add(1);
                *v = t as u16; // The most frequent case.
            } else if t == Utf8::INCOMPLETE {
                continue;
            } else {
                let v = output_cursor;
                output_cursor = v.add(1);
                *v = Utf16::lead_surrogate(t);
                let v_2 = output_cursor;
                output_cursor = v_2.add(1);
                *v_2 = Utf16::trail_surrogate(t);
            }
            // Fast path for ascii sequences.
            let remaining = rt::ptr_diff(end, cursor) as usize;
            let max_buffer = rt::ptr_diff(max_buffer_end, output_cursor) as usize;
            let max_length = remaining.min(max_buffer) as i32;
            let ascii_length = non_ascii_start(cursor, max_length as u32) as i32;
            copy_chars_u8_u16_2(output_cursor, cursor, ascii_length as usize);
            cursor = cursor.offset(ascii_length as isize);
            output_cursor = output_cursor.offset(ascii_length as isize);
        }
        (*this).current.pos.bytes =
            (*chunk).start.bytes.wrapping_add(rt::ptr_diff(cursor, (*chunk).data.get()) as usize);
        (*this).current.pos.chars = (*this)
            .current
            .pos
            .chars
            .wrapping_add(rt::ptr_diff(output_cursor, (*(this as *mut Utf16CharacterStream)).buffer_end) as usize);
        (*this).current.pos.incomplete_char = incomplete_char;
        (*this).current.pos.state = state;
        (*this).current.chunk_no = (*this).current.chunk_no.wrapping_add((cursor == end) as usize);
        (*(this as *mut Utf16CharacterStream)).buffer_end = output_cursor;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Fetch a new chunk (assuming current is at the end of the current data).
    pub unsafe fn fetch_chunk(this: *mut Self) -> bool {
        // Clone Utf8ExternalStreamingStreams have a null source stream, and
        // therefore can't fetch any new data.
        // Utf8ExternalStreamingStreams that have been cloned are not allowed to fetch
        // any more.
        check_le!(
            (*this).current.pos.bytes,
            String::MAX_LENGTH as usize,
            c"current_.pos.bytes <= static_cast<size_t>(v8::String::kMaxLength)"
        );
        let mut chunk: *const u8 = std::ptr::null::<u8>();
        let mut length = ExternalSourceStream::get_more_data((*this).source_stream, &raw mut chunk);
        // We can't handle more data than the max string length.
        check_le!(
            length,
            (String::MAX_LENGTH as usize).wrapping_sub((*this).current.pos.bytes),
            c"length <= static_cast<size_t>(v8::String::kMaxLength) - current_.pos.bytes"
        );
        vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::emplace_back_str(
            (*this).chunks.arrow(),
            &raw mut chunk,
            &raw mut length,
            &raw mut (*this).current.pos,
        );
        length > 0
    }

    /// Search through the chunks and set current to point to the given position.
    /// (This call is potentially expensive.)
    pub unsafe fn search_position(this: *mut Self, position: usize) {
        // If current already points to the right position, we're done.
        //
        // This is expected to be the common case, since we typically call
        // fill_buffer right after the current buffer.
        if (*this).current.pos.chars == position {
            return;
        }
        // No chunks. Fetch at least one, so we can assume !chunks->empty() below.
        if vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::empty(
            (*this).chunks.arrow(),
        ) {
            Self::fetch_chunk(this);
        }
        // Search for the last chunk whose start position is less or equal to
        // position.
        let mut chunk_no =
            vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::size(
                (*this).chunks.arrow(),
            )
            .wrapping_sub(1);
        while chunk_no > 0 && (*Self::get_chunk(this, chunk_no)).start.chars > position {
            chunk_no -= 1;
        }
        // Did we find the terminating (zero-length) chunk? Then we're seeking
        // behind the end of the data, and position does not exist.
        // Set current to point to the terminating chunk.
        if (*Self::get_chunk(this, chunk_no)).length == 0 {
            (*this).current =
                Utf8ExternalStreamingStreamPosition { chunk_no, pos: (*Self::get_chunk(this, chunk_no)).start };
            return;
        }
        // Did we find the non-last chunk? Then our position must be within chunk_no.
        if chunk_no.wrapping_add(1)
            < vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::size(
                (*this).chunks.arrow(),
            )
        {
            // Fancy-pants optimization for ASCII chunks within a utf-8 stream.
            // (Many web sites declare utf-8 encoding, but use only (or almost only) the
            //  ASCII subset for their JavaScript sources. We can exploit this, by
            //  checking whether the # bytes in a chunk are equal to the # chars, and if
            //  so avoid the expensive skip_to_position.)
            let ascii_only_chunk = (*Self::get_chunk(this, chunk_no)).start.incomplete_char == 0
                && (*Self::get_chunk(this, chunk_no)).start.state == Utf8DfaDecoder::ACCEPT
                && (*Self::get_chunk(this, chunk_no.wrapping_add(1)))
                    .start
                    .bytes
                    .wrapping_sub((*Self::get_chunk(this, chunk_no)).start.bytes)
                    == (*Self::get_chunk(this, chunk_no.wrapping_add(1)))
                        .start
                        .chars
                        .wrapping_sub((*Self::get_chunk(this, chunk_no)).start.chars);
            if ascii_only_chunk {
                let skip = position.wrapping_sub((*Self::get_chunk(this, chunk_no)).start.chars);
                (*this).current = Utf8ExternalStreamingStreamPosition {
                    chunk_no,
                    pos: StreamPosition {
                        bytes: (*Self::get_chunk(this, chunk_no)).start.bytes.wrapping_add(skip),
                        chars: (*Self::get_chunk(this, chunk_no)).start.chars.wrapping_add(skip),
                        incomplete_char: 0,
                        state: Utf8DfaDecoder::ACCEPT,
                    },
                };
            } else {
                (*this).current =
                    Utf8ExternalStreamingStreamPosition { chunk_no, pos: (*Self::get_chunk(this, chunk_no)).start };
                Self::skip_to_position(this, position);
            }
            // Since position was within the chunk, skip_to_position should have found
            // something.
            return;
        }
        // What's left: We're in the last, non-terminating chunk. Our position
        // may be in the chunk, but it may also be in 'future' chunks, which we'll
        // have to obtain.
        (*this).current =
            Utf8ExternalStreamingStreamPosition { chunk_no, pos: (*Self::get_chunk(this, chunk_no)).start };
        let mut have_more_data = true;
        let mut found = Self::skip_to_position(this, position);
        while have_more_data && !found {
            have_more_data = Self::fetch_chunk(this);
            found = have_more_data && Self::skip_to_position(this, position);
        }
        // We'll return with a postion != the desired position only if we're out
        // of data. In that case, we'll point to the terminating chunk.
    }

    pub unsafe fn fill_buffer(this: *mut Self, position: usize) -> usize {
        (*(this as *mut Utf16CharacterStream)).buffer_cursor = &raw mut (*this).base.buffer as *const u16;
        (*(this as *mut Utf16CharacterStream)).buffer_end = &raw mut (*this).base.buffer as *const u16;
        Self::search_position(this, position);
        let mut out_of_data = (*this).current.chunk_no
            != vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::size(
                (*this).chunks.arrow(),
            )
            && (*Self::get_chunk(this, (*this).current.chunk_no)).length == 0
            && (*this).current.pos.incomplete_char == 0;
        if out_of_data {
            return 0;
        }
        // Fill the buffer, until we have at least one char (or are out of data).
        // (The embedder might give us 1-byte blocks within a utf-8 char, so we
        //  can't guarantee progress with one chunk. Thus we iterate.)
        while !out_of_data
            && (*(this as *mut Utf16CharacterStream)).buffer_cursor == (*(this as *mut Utf16CharacterStream)).buffer_end
        {
            // At end of current data, but there might be more? Then fetch it.
            if (*this).current.chunk_no
                == vector::<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>::size(
                    (*this).chunks.arrow(),
                )
            {
                out_of_data = !Self::fetch_chunk(this);
            }
            Self::fill_buffer_from_current_chunk(this);
        }
        rt::ptr_diff(
            (*(this as *mut Utf16CharacterStream)).buffer_end,
            (*(this as *mut Utf16CharacterStream)).buffer_cursor,
        ) as usize
    }
}

impl ScannerStream {
    // ----------------------------------------------------------------------------
    // ScannerStream: Create stream instances.

    pub unsafe fn for_(isolate: *mut Isolate, data: Handle<string::String>) -> *mut Utf16CharacterStream {
        Self::for_with_start_pos(isolate, data, 0, string::String::length(data.arrow().arrow()) as i32)
    }

    pub unsafe fn for_with_start_pos(
        isolate: *mut Isolate,
        mut data: Handle<string::String>,
        start_pos: i32,
        end_pos: i32,
    ) -> *mut Utf16CharacterStream {
        check_ge!(start_pos, 0, c"start_pos >= 0");
        check_le_2!(start_pos, end_pos, c"start_pos <= end_pos");
        let _cmp = cmp_le_impl_i32_u32(end_pos, string::String::length(data.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"end_pos <= data->length()");
        let mut start_offset: usize = 0;
        if is_sliced_string_heap_object(data.deref().base) {
            let string =
                cast::<Tagged<string::String>, Tagged<SlicedString>, SlicedString, string::String>(data.deref());
            start_offset = SlicedString::offset(string.arrow()) as usize;
            let mut parent = SlicedString::parent(string.arrow());
            if is_thin_string_heap_object(parent.base) {
                <Tagged<string::String>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                    &raw mut parent,
                    ThinString::actual(
                        cast::<Tagged<string::String>, Tagged<ThinString>, ThinString, string::String>(parent).arrow(),
                    ),
                );
            }
            data = handle::<Tagged<string::String>, string::String>(parent, isolate);
        } else {
            data = string::String::flatten_isolate_string_handle(isolate, data, AllocationType::Young);
        }
        if is_external_one_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<BufferedCharacterStream<ExternalStringStream<u8>>>())
                as *mut BufferedCharacterStream<ExternalStringStream<u8>>;
            BufferedCharacterStream::<ExternalStringStream<u8>>::construct(
                p,
                start_pos as usize,
                cast::<Tagged<string::String>, Tagged<ExternalOneByteString>, ExternalOneByteString, string::String>(
                    data.deref(),
                ),
                start_offset,
                end_pos as usize,
            );
            p as *mut Utf16CharacterStream
        } else if is_external_two_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<UnbufferedCharacterStream<ExternalStringStream<u16>>>())
                as *mut UnbufferedCharacterStream<ExternalStringStream<u16>>;
            UnbufferedCharacterStream::<ExternalStringStream<u16>>::construct(
                p,
                start_pos as usize,
                cast::<Tagged<string::String>, Tagged<ExternalTwoByteString>, ExternalTwoByteString, string::String>(
                    data.deref(),
                ),
                start_offset,
                end_pos as usize,
            );
            p as *mut Utf16CharacterStream
        } else if is_seq_one_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<BufferedCharacterStream<OnHeapStream<u8>>>())
                as *mut BufferedCharacterStream<OnHeapStream<u8>>;
            BufferedCharacterStream::<OnHeapStream<u8>>::construct(
                p,
                start_pos as usize,
                cast::<Handle<string::String>, Handle<SeqOneByteString>, SeqOneByteString, string::String>(data),
                start_offset,
                end_pos as usize,
            );
            p as *mut Utf16CharacterStream
        } else if is_seq_two_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<RelocatingCharacterStream>()) as *mut RelocatingCharacterStream;
            RelocatingCharacterStream::construct(
                p,
                isolate,
                start_pos as usize,
                cast::<Handle<string::String>, Handle<SeqTwoByteString>, SeqTwoByteString, string::String>(data),
                start_offset,
                end_pos as usize,
            );
            p as *mut Utf16CharacterStream
        } else {
            unreachable!()
        }
    }

    pub unsafe fn for_testing(
        data: *const i8,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        Self::for_testing_with_length(data, rt::strlen(data))
    }

    pub unsafe fn for_testing_with_length(
        mut data: *const i8,
        length: usize,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        if data.is_null() {
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = NON_NULL_EMPTY_STRING.p() as *const i8;
        }
        let p = rt::operator_new(size_of::<BufferedCharacterStream<TestingStream<u8>>>())
            as *mut BufferedCharacterStream<TestingStream<u8>>;
        BufferedCharacterStream::<TestingStream<u8>>::construct(p, 0, data as *const u8, length);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }
}

/// We don't want to pass in a null pointer into the character stream,
/// because then the one-past-the-end pointer is undefined, so instead pass
/// through this static array.
pub static NON_NULL_EMPTY_STRING: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn for_testing_u16(
        mut data: *const u16,
        length: usize,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        if data.is_null() {
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = NON_NULL_EMPTY_UINT16_T_STRING.p() as *const u16;
        }
        let p = rt::operator_new(size_of::<UnbufferedCharacterStream<TestingStream<u16>>>())
            as *mut UnbufferedCharacterStream<TestingStream<u16>>;
        UnbufferedCharacterStream::<TestingStream<u16>>::construct(p, 0, data, length);
        unique_ptr::with_p(p as *mut Utf16CharacterStream)
    }
}

/// We don't want to pass in a null pointer into the character stream,
/// because then the one-past-the-end pointer is undefined, so instead pass
/// through this static array.
pub static NON_NULL_EMPTY_UINT16_T_STRING: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn for_external_source_stream_base(
        source_stream: *mut ExternalSourceStreamBase,
        encoding: StreamedSourceEncoding,
    ) -> *mut Utf16CharacterStream {
        match encoding {
            StreamedSourceEncoding::TWO_BYTE => {
                let p = rt::operator_new(size_of::<UnbufferedCharacterStream<ChunkedStream<u16>>>())
                    as *mut UnbufferedCharacterStream<ChunkedStream<u16>>;
                UnbufferedCharacterStream::<ChunkedStream<u16>>::construct(
                    p,
                    0,
                    source_stream as *mut ExternalSourceStream,
                );
                p as *mut Utf16CharacterStream
            }
            StreamedSourceEncoding::ONE_BYTE => {
                let p = rt::operator_new(size_of::<BufferedCharacterStream<ChunkedStream<u8>>>())
                    as *mut BufferedCharacterStream<ChunkedStream<u8>>;
                BufferedCharacterStream::<ChunkedStream<u8>>::construct(
                    p,
                    0,
                    source_stream as *mut ExternalSourceStream,
                );
                p as *mut Utf16CharacterStream
            }
            StreamedSourceEncoding::WINDOWS_1252 => {
                let p = rt::operator_new(size_of::<Windows1252CharacterStream>()) as *mut Windows1252CharacterStream;
                Windows1252CharacterStream::construct(p, 0, source_stream as *mut ExternalSourceStream);
                p as *mut Utf16CharacterStream
            }
            StreamedSourceEncoding::UTF8 => {
                let p = rt::operator_new(size_of::<Utf8ExternalStreamingStream>()) as *mut Utf8ExternalStreamingStream;
                Utf8ExternalStreamingStream::construct(p, source_stream as *mut ExternalSourceStream);
                p as *mut Utf16CharacterStream
            }
            StreamedSourceEncoding::FLEXIBLE_UTF16 => {
                let p = rt::operator_new(size_of::<FlexibleUnbufferedCharacterStream>())
                    as *mut FlexibleUnbufferedCharacterStream;
                FlexibleUnbufferedCharacterStream::construct(p, 0, source_stream as *mut FlexibleExternalSourceStream);
                p as *mut Utf16CharacterStream
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/parsing/scanner_character_streams.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

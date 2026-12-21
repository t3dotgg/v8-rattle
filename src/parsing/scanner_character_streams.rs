// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-character-streams.cc, src/parsing/scanner-character-streams.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_primitive::{ExternalStringResourceBase, String};
use crate::include::v8_script::{
    ChunkEncoding, ExternalSourceStream, ExternalSourceStreamBase, FlexibleExternalSourceStream,
    FlexibleExternalSourceStreamChunk, StreamedSourceEncoding,
};
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED};
use crate::lib::iterator::ne_ptr___wrap_iter;
use crate::lib::memory::{
    CallI8, DefaultDeleteArray, NewWith3Values, UniquePtrArray, allocator, default_delete, make_shared, shared_ptr,
    unique_ptr,
};
use crate::lib::vector::vector;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_ge, check_le, check_le_3, unreachable};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::algorithm::transform_u16;
use crate::src::copies::lib::memory::{make_unique_buffered_character_stream, make_unique_unbuffered_character_stream};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle_2, handle};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScannerStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExternalStringLock {
    /// Not nullptr.
    pub resource: Ptr<ExternalStringResourceBase>,
}

#[cfg(not(feature = "libv8.so"))]
impl ScopedExternalStringLock {
    #[inline]
    pub unsafe fn new(string: Tagged<ExternalString>) -> Self {
        let mut this = Self { resource: Ptr::null() };
        rt::dcheck!(!string.base.is_null());
        if is_external_one_byte_string_heap_object(string.base) {
            this.resource = cast::<ExternalOneByteString, ExternalString, _, Tagged<ExternalOneByteString>>(string)
                .resource()
                .cast();
        } else {
            rt::dcheck!(is_external_two_byte_string_heap_object(string.base));
            this.resource = cast::<ExternalTwoByteString, ExternalString, _, Tagged<ExternalTwoByteString>>(string)
                .resource()
                .cast();
        }
        rt::dcheck!(!this.resource.is_null());
        this.resource.dyn_lock();
        this
    }

    /// Copying a lock increases the locking depth.
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let this = Self { resource: other.resource };
        this.resource.dyn_lock();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.resource.dyn_unlock(); }
}

pub const UTF8_BOM: u32 = 0xFEFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range<Char> {
    pub start: Ptr<Char>,
    pub end: Ptr<Char>,
}

impl<Char: Copy> Range<Char> {
    #[inline]
    pub unsafe fn length(&self) -> usize { rt::ptr_diff(self.end, self.start) as usize }
}

/// A Char stream backed by an on-heap SeqOneByteString or SeqTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapStream<Char, T = SeqOneByteString> {
    pub string: Handle_2<T>,
    pub start_offset: usize,
    pub length: usize,
    pub _of: PhantomData<(Char, T)>,
}

impl<Char: Copy, T: Copy> OnHeapStream<Char, T> {
    #[inline]
    pub unsafe fn new(string: Handle_2<T>, start_offset: usize, end: usize) -> Self {
        Self { string, start_offset, length: end, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let this = Self { string: Handle_2::new(), start_offset: 0, length: 0, _of: PhantomData };
        unreachable!()
    }
}

impl OnHeapStream<u8> {
    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(
        &self,
        pos: usize,
        stats: Ptr<RuntimeCallStats>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Range<u8> {
        Range::<u8> {
            start: self.string.get_chars(*no_gc).add(self.start_offset.wrapping_add(self.length.min(pos))),
            end: self.string.get_chars(*no_gc).add(self.start_offset.wrapping_add(self.length)),
        }
    }
}

impl OnHeapStream<u16, SeqTwoByteString> {
    #[inline]
    pub unsafe fn get_data_at(
        &self,
        pos: usize,
        stats: Ptr<RuntimeCallStats>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Range<u16> {
        Range::<u16> {
            start: self.string.get_chars(*no_gc).add(self.start_offset.wrapping_add(self.length.min(pos))),
            end: self.string.get_chars(*no_gc).add(self.start_offset.wrapping_add(self.length)),
        }
    }

    pub const CAN_BE_CLONED: bool = false;
}

pub const CAN_ACCESS_HEAP: bool = true;

/// A Char stream backed by an off-heap ExternalOneByteString or
/// ExternalTwoByteString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringStream<Char> {
    pub lock: ScopedExternalStringLock,
    pub data: Ptr<Char>,
    pub length: usize,
}

impl<Char: Copy> ExternalStringStream<Char> {
    #[inline]
    pub unsafe fn destroy(&self) { self.lock.destroy(); }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { lock: ScopedExternalStringLock::new_copy(other.lock.p()), data: other.data, length: other.length }
    }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(&self, pos: usize, stats: Ptr<RuntimeCallStats>) -> Range<Char> {
        Range::<Char> { start: self.data.add(self.length.min(pos)), end: self.data.add(self.length) }
    }
}

impl ExternalStringStream<u8> {
    #[inline]
    pub unsafe fn new(string: Tagged<ExternalOneByteString>, start_offset: usize, length: usize) -> Self {
        Self {
            lock: ScopedExternalStringLock::new(Tagged::from_tagged(string)),
            data: string.get_chars().add(start_offset),
            length,
        }
    }
}

impl ExternalStringStream<u16> {
    #[inline]
    pub unsafe fn new(string: Tagged<ExternalTwoByteString>, start_offset: usize, length: usize) -> Self {
        Self {
            lock: ScopedExternalStringLock::new(Tagged::from_tagged(string)),
            data: string.get_chars().add(start_offset),
            length,
        }
    }

    pub const CAN_BE_CLONED: bool = true;
}

pub const EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP: bool = false;

/// A Char stream for a thread that works for another one, on a source that both
/// read.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSourceStream<Char> {
    pub data: Ptr<Char>,
    pub length: usize,
    pub stop: Ptr<AtomicBool>,
}

impl<Char: Copy> SharedSourceStream<Char> {
    #[inline]
    pub unsafe fn new(data: Ptr<Char>, length: usize, stop: Ptr<AtomicBool>) -> Self { Self { data, length, stop } }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(&self, pos: usize, stats: Ptr<RuntimeCallStats>) -> Range<Char> {
        if pos >= self.length || self.stop.load(MEMORY_ORDER_RELAXED) {
            return Range::<Char> { start: self.data.add(self.length), end: self.data.add(self.length) };
        }
        // Not all at once, so that the thread notices soon when it has to stop.
        Range::<Char> { start: self.data.add(pos), end: self.data.add(self.length.min(pos.wrapping_add(MAX_RANGE))) }
    }
}

impl SharedSourceStream<u16> {
    pub const CAN_BE_CLONED: bool = true;
}

pub const SHARED_SOURCE_STREAM_CAN_ACCESS_HEAP: bool = false;

pub const MAX_RANGE: usize = 4096;

/// A Char stream backed by a C array. Testing only.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingStream<Char> {
    pub data: Ptr<Char>,
    pub length: usize,
}

impl<Char: Copy> TestingStream<Char> {
    #[inline]
    pub unsafe fn new(data: Ptr<Char>, length: usize) -> Self { Self { data, length } }

    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(&self, pos: usize, stats: Ptr<RuntimeCallStats>) -> Range<Char> {
        Range::<Char> { start: self.data.add(self.length.min(pos)), end: self.data.add(self.length) }
    }
}

impl TestingStream<u16> {
    pub const CAN_BE_CLONED: bool = true;
}

pub const TESTING_STREAM_CAN_ACCESS_HEAP: bool = false;

/// A Char stream backed by multiple source-stream provided off-heap chunks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStream<Char> {
    pub vptr: Ptr<rt::Table>,
    pub source: Ptr<ExternalSourceStream>,
    pub chunks: shared_ptr<vector<ChunkedStreamChunk<Char>, allocator<ChunkedStreamChunk<Char>>>>,
    pub _of: PhantomData<Char>,
}

impl ChunkedStream<u8> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CHUNKED_STREAM_U8_VTABLE));
        self.chunks.destroy();
    }

    #[inline]
    pub unsafe fn new(source: Ptr<ExternalSourceStream>) -> Self {
        Self { vptr: Ptr::new(rt::table!(CHUNKED_STREAM_U8_VTABLE)), source, chunks: make_shared(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CHUNKED_STREAM_U8_VTABLE)),
            source: Ptr::null(),
            chunks: shared_ptr::new_copy(other.chunks),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn process_chunk(&self, data: Ptr<u8>, mut position: usize, length: usize) {
        // Incoming data has to be aligned to Char size.
        // DCHECK_EQ(0, length % sizeof(Char));
        self.chunks.emplace_back_usize(Ptr::to(&mut { data }), position.p(), Ptr::to(&mut { length }));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        // DCHECK_NOT_NULL(source);
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: Ptr<u8> = Ptr::null();
        let length = self.source.get_more_data(data.p());
        // We can't handle more data than the max string length.
        check_le!(
            length,
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        self.process_chunk(data, position, length);
    }
}

impl ChunkedStream<u16> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CHUNKED_STREAM_U16_VTABLE));
        self.chunks.destroy();
    }

    #[inline]
    pub unsafe fn new(source: Ptr<ExternalSourceStream>) -> Self {
        Self { vptr: Ptr::new(rt::table!(CHUNKED_STREAM_U16_VTABLE)), source, chunks: make_shared(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CHUNKED_STREAM_U16_VTABLE)),
            source: Ptr::null(),
            chunks: shared_ptr::new_copy(other.chunks),
            _of: PhantomData,
        }
    }

    pub const CAN_BE_CLONED: bool = true;

    #[inline]
    pub unsafe fn process_chunk(&self, data: Ptr<u8>, mut position: usize, length: usize) {
        // Incoming data has to be aligned to Char size.
        // DCHECK_EQ(0, length % sizeof(Char));
        self.chunks.emplace_back_usize(
            Ptr::to(&mut data.cast()),
            position.p(),
            Ptr::to(&mut (length / size_of::<u16>())),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        // DCHECK_NOT_NULL(source);
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: Ptr<u8> = Ptr::null();
        let length = self.source.get_more_data(data.p());
        // We can't handle more data than the max string length.
        check_le!(
            length / size_of::<u16>(),
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        self.process_chunk(data, position, length);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStreamChunk<Char> {
    pub data: UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>,
    /// The logical position of data.
    pub position: usize,
    pub length: usize,
}

impl<Char: Copy> ChunkedStreamChunk<Char> {
    #[inline]
    pub unsafe fn new(data: Ptr<Char>, position: usize, length: usize) -> Self {
        Self { data: UniquePtrArray::with_ptr(data), position, length }
    }

    #[inline]
    pub unsafe fn end_position(&self) -> usize { self.position.wrapping_add(self.length) }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { data: UniquePtrArray::new_move(other.data.p()), position: other.position, length: other.length }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    {
        self.data.destroy();
    }
}

impl<Char: Copy> ChunkedStream<Char> {
    /// The no_gc argument is only here because of the templated way this class
    /// is used along with other implementations that require V8 heap access.
    #[inline]
    pub unsafe fn get_data_at(&self, pos: usize, stats: Ptr<RuntimeCallStats>) -> Range<Char>
    where
        Self: FetchChunk,
    {
        let chunk = self.find_chunk(pos, stats);
        let buffer_end = chunk.length;
        let buffer_pos = buffer_end.min(pos.wrapping_sub(chunk.position));
        Range::<Char> { start: chunk.data.get().add(buffer_pos), end: chunk.data.get().add(buffer_end) }
    }

    #[inline]
    pub unsafe fn find_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) -> Ptr<ChunkedStreamChunk<Char>>
    where
        Self: FetchChunk,
    {
        while self.chunks.empty() {
            <Self as FetchChunk>::fetch_chunk(self, 0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position >= self.chunks.back_mut().end_position() && self.chunks.back_mut().length > 0 {
            <Self as FetchChunk>::fetch_chunk(self, self.chunks.back_mut().end_position(), stats);
        }
        // Walk backwards.
        let range = reversed(self.chunks.deref());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let chunk = begin.deref();
            if chunk.position <= position {
                return chunk;
            }
            begin.inc();
        }
        unreachable!()
    }
}

pub const CHUNKED_STREAM_CAN_ACCESS_HEAP: bool = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkedStreamVtable<Char> {
    pub process_chunk: unsafe fn(*mut ChunkedStream<Char>, *const u8, usize, usize),
    pub _of: PhantomData<Char>,
}

pub static CHUNKED_STREAM_U8_VTABLE: rt::Const<(rt::VTable<ChunkedStreamVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ChunkedStreamVtable::<u8> {
        process_chunk: |p0, p1, p2, p3| unsafe { (*p0).process_chunk(Ptr::new(p1), p2, p3) },
        _of: PhantomData,
    },
},));

pub static CHUNKED_STREAM_U16_VTABLE: rt::Const<(rt::VTable<ChunkedStreamVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ChunkedStreamVtable::<u16> {
            process_chunk: |p0, p1, p2, p3| unsafe { (*p0).process_chunk(Ptr::new(p1), p2, p3) },
            _of: PhantomData,
        },
    },));

impl<Char: Copy> NewWithZone<Ptr<ChunkedStreamChunk<Char>>, false, (), (), (), false> for ChunkedStreamChunk<Char> {
    #[inline(always)]
    unsafe fn new(other: Ptr<ChunkedStreamChunk<Char>>) -> Self { ChunkedStreamChunk::<Char>::new_move(other) }
}

impl<Char: Copy> NewWith3Values<Ptr<Char>, usize, usize> for ChunkedStreamChunk<Char> {
    #[inline(always)]
    unsafe fn new(data: Ptr<Char>, position: usize, length: usize) -> Self {
        ChunkedStreamChunk::<Char>::new(data, position, length)
    }
}

pub trait FetchChunk: Sized {
    unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>);
}

rt::forward!(ChunkedStream<u8> as FetchChunk: fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) = Self::fetch_chunk);
rt::forward!(ChunkedStream<u16> as FetchChunk: fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) = Self::fetch_chunk);

/// A Char stream backed by multiple source-stream provided embedder-owned
/// chunks, which can be either 8-bit (ONE_BYTE) or 16-bit (TWO_BYTE)
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleUnbufferedCharacterStream {
    pub vptr: Ptr<rt::Table>,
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
    pub buffer_start: Ptr<u16>,
    pub buffer_cursor: Ptr<u16>,
    pub buffer_end: Ptr<u16>,
    pub buffer_pos: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub has_parser_error: bool,
    pub local_buffer: [u16; FlexibleUnbufferedCharacterStream::LOCAL_BUFFER_SIZE],
    pub source: Ptr<FlexibleExternalSourceStream>,
    pub chunks: shared_ptr<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>,
}

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE));
        self.chunks.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, source: Ptr<FlexibleExternalSourceStream>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE));
        self.m().source = source;
        self.m().chunks =
            make_shared::<vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>>();
        self.m().buffer_pos = pos;
    }

    pub const CAN_BE_CLONED: bool = true;

    pub const CAN_ACCESS_HEAP: bool = false;

    #[inline]
    pub unsafe fn can_access_heap(&self) -> bool { Self::CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn can_be_cloned(&self) -> bool { Self::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct_copy(self.p());
        unique_ptr::with_ptr(p.cast())
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let chunk = self.find_chunk(position, self.runtime_call_stats());
        let offset = position.wrapping_sub(chunk.position);
        if offset >= chunk.length_in_characters {
            self.m().buffer_start = EMPTY_BUFFER.p().cast();
            self.m().buffer_end = EMPTY_BUFFER.p().cast();
            self.m().buffer_cursor = EMPTY_BUFFER.p().cast();
            return false;
        }
        if matches!(chunk.encoding, ChunkEncoding::TwoByte) {
            // Expose the raw 16-bit chunk memory directly
            let data = chunk.data.cast::<u16>();
            self.m().buffer_start = data.add(offset);
            self.m().buffer_end = data.add(chunk.length_in_characters);
            self.m().buffer_cursor = self.buffer_start;
        } else {
            // Widen 8-bit characters into the local buffer
            let to_read = Self::LOCAL_BUFFER_SIZE.min(chunk.length_in_characters.wrapping_sub(offset));
            copy_chars_u8_u16_2(self.local_buffer.p().raw() as *mut u16, chunk.data.add(offset).raw(), to_read);
            self.m().buffer_start = self.local_buffer.p().cast();
            self.m().buffer_end = self.local_buffer.p().cast::<u16>().add(to_read);
            self.m().buffer_cursor = self.buffer_start;
        }
        rt::dcheck!(self.buffer_start <= self.buffer_end);
        true
    }
}

pub static EMPTY_BUFFER: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() =
            Utf16CharacterStream::with_buffer_start(Ptr::null(), Ptr::null(), Ptr::null(), other.pos());
        self.m().vptr = Ptr::new(rt::table!(FLEXIBLE_UNBUFFERED_CHARACTER_STREAM_VTABLE));
        self.m().source = other.source;
        self.m().chunks = shared_ptr::new_copy(other.chunks);
    }

    pub const LOCAL_BUFFER_SIZE: usize = 512;

    #[inline]
    pub unsafe fn find_chunk(
        &self,
        position: usize,
        stats: Ptr<RuntimeCallStats>,
    ) -> FlexibleExternalSourceStreamChunk {
        if self.chunks.empty() {
            self.fetch_chunk(0, stats);
        }
        // Walk forwards while the position is in front of the current chunk.
        while position >= self.chunks.back_mut().end_position() && self.chunks.back_mut().length_in_characters > 0 {
            self.fetch_chunk(self.chunks.back_mut().end_position(), stats);
        }
        // Walk backwards.
        let range = reversed(self.chunks.deref());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let chunk = begin.deref();
            if chunk.position <= position {
                return *chunk;
            }
            begin.inc();
        }
        unreachable!()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        rt::dcheck!(!self.source.is_null());
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk = self.source.get_next_chunk();
        check_le!(
            chunk.length_in_characters,
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"chunk.length_in_characters <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        self.chunks.emplace_back_with_arg::<FlexibleExternalSourceStreamChunk, _>(chunk.p());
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
    type_info: ptr::null(),
    slots: FlexibleUnbufferedCharacterStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned() },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

rt::derives!(FlexibleUnbufferedCharacterStream as Utf16CharacterStream);

/// Provides a buffered utf-16 view on the bytes from the underlying ByteStream.
/// Chars are buffered if either the underlying stream isn't utf-16 or the
/// underlying utf-16 stream might move (is on-heap).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferedCharacterStream<T> {
    pub vptr: Ptr<rt::Table>,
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
    pub buffer_start: Ptr<u16>,
    pub buffer_cursor: Ptr<u16>,
    pub buffer_end: Ptr<u16>,
    pub buffer_pos: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub has_parser_error: bool,
    pub buffer: [u16; BUFFER_SIZE],
    pub byte_stream: T,
}

impl BufferedCharacterStream<ChunkedStream<u8>> {
    #[inline]
    pub unsafe fn destroy_chunked_stream(&self) {
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        self.byte_stream.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<ExternalSourceStream>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        self.m().byte_stream = ChunkedStream::<u8>::new(args);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(range.length());
        copy_chars_u8_u16_2(self.buffer.p().raw() as *mut u16, range.start.raw(), length);
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        self.m().byte_stream = ChunkedStream::<u8>::new_copy(other.byte_stream.p());
    }
}

impl BufferedCharacterStream<ExternalStringStream<u8>> {
    #[inline]
    pub unsafe fn destroy_external_string_stream(&self) {
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        self.byte_stream.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Tagged<ExternalOneByteString>, args_2: usize, args_3: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        self.m().byte_stream = ExternalStringStream::<u8>::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(range.length());
        copy_chars_u8_u16_2(self.buffer.p().raw() as *mut u16, range.start.raw(), length);
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        self.m().byte_stream = ExternalStringStream::new_copy(other.byte_stream.p());
    }
}

impl<T: Copy> BufferedCharacterStream<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Utf16CharacterStream::destroy(self); }

    #[inline]
    pub unsafe fn can_be_cloned<const N: bool>(&self) -> bool { N }

    #[inline]
    pub unsafe fn clone<const N: bool>(&self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>
    where
        Self: ConstructCopy,
    {
        check!(self.can_be_cloned::<N>(), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        <Self as ConstructCopy>::construct_copy(&p, self.p());
        unique_ptr::with_ptr(p.cast())
    }

    #[inline]
    pub unsafe fn can_access_heap<const N: bool>(&self) -> bool { N }
}

impl BufferedCharacterStream<SharedSourceStream<u8>> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<BufferedCharacterStreamVtable<SharedSourceStream<u8>>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<u8>, args_2: usize, args_3: Ptr<AtomicBool>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE));
        self.m().byte_stream = SharedSourceStream::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(range.length());
        copy_chars_u8_u16_2(self.buffer.p().raw() as *mut u16, range.start.raw(), length);
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE));
        self.m().byte_stream = other.byte_stream;
    }
}

impl BufferedCharacterStream<OnHeapStream<u8>> {
    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Handle_2<SeqOneByteString>, args_2: usize, args_3: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE));
        self.m().byte_stream = <OnHeapStream<u8>>::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let mut no_gc = DisallowGarbageCollection::new();
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats(), no_gc.p());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(range.length());
        copy_chars_u8_u16_2(self.buffer.p().raw() as *mut u16, range.start.raw(), length);
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE));
        self.m().byte_stream = OnHeapStream::new_copy(other.byte_stream.p());
    }
}

impl BufferedCharacterStream<TestingStream<u8>> {
    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<u8>, args_2: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE));
        self.m().byte_stream = TestingStream::new(args, args_2);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = BUFFER_SIZE.min(range.length());
        copy_chars_u8_u16_2(self.buffer.p().raw() as *mut u16, range.start.raw(), length);
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE));
        self.m().byte_stream = other.byte_stream;
    }
}

pub const BUFFER_SIZE: usize = 2048;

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
    type_info: ptr::null(),
    slots: BufferedCharacterStreamVtable::<ChunkedStream<u8>> {
        destroy: |p0| unsafe { (*p0).destroy_chunked_stream() },
        delete: |p0| unsafe {
            (*p0).destroy_chunked_stream();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ ChunkedStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone::<{ ChunkedStream::<u16>::CAN_BE_CLONED }>() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ CHUNKED_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

rt::derives!([T: Copy] BufferedCharacterStream<T> as Utf16CharacterStream);

pub static BUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<ExternalStringStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedCharacterStreamVtable::<ExternalStringStream<u8>> {
        destroy: |p0| unsafe { (*p0).destroy_external_string_stream() },
        delete: |p0| unsafe {
            (*p0).destroy_external_string_stream();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ ExternalStringStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone::<{ ExternalStringStream::<u16>::CAN_BE_CLONED }>() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static BUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<OnHeapStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedCharacterStreamVtable::<OnHeapStream<u8>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe {
            (*p0).can_be_cloned::<{ OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }>()
        },
        clone: |p0| unsafe { (*p0).clone::<{ OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }>() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static BUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<SharedSourceStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedCharacterStreamVtable::<SharedSourceStream<u8>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ SharedSourceStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone::<{ SharedSourceStream::<u16>::CAN_BE_CLONED }>() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ SHARED_SOURCE_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static BUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE: rt::Const<(
    rt::VTable<BufferedCharacterStreamVtable<TestingStream<u8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BufferedCharacterStreamVtable::<TestingStream<u8>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ TestingStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone::<{ TestingStream::<u16>::CAN_BE_CLONED }>() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ TESTING_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(&self, other: Ptr<Self>);
}

rt::forward!(BufferedCharacterStream<ChunkedStream<u8>> as ConstructCopy: construct_copy(&self, other: Ptr<BufferedCharacterStream<ChunkedStream<u8>>>) = Self::construct_copy);
rt::forward!(BufferedCharacterStream<ExternalStringStream<u8>> as ConstructCopy: construct_copy(&self, other: Ptr<BufferedCharacterStream<ExternalStringStream<u8>>>) = Self::construct_copy);
rt::forward!(BufferedCharacterStream<OnHeapStream<u8>> as ConstructCopy: construct_copy(&self, other: Ptr<BufferedCharacterStream<OnHeapStream<u8>>>) = Self::construct_copy);
rt::forward!(BufferedCharacterStream<SharedSourceStream<u8>> as ConstructCopy: construct_copy(&self, other: Ptr<BufferedCharacterStream<SharedSourceStream<u8>>>) = Self::construct_copy);
rt::forward!(BufferedCharacterStream<TestingStream<u8>> as ConstructCopy: construct_copy(&self, other: Ptr<BufferedCharacterStream<TestingStream<u8>>>) = Self::construct_copy);

/// Provides an unbuffered utf-16 view on the bytes from the underlying
/// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnbufferedCharacterStream<T> {
    pub base: Utf16CharacterStream,
    pub byte_stream: T,
}

rt::derives!([T: Copy] UnbufferedCharacterStream<T>, base: Utf16CharacterStream);

impl UnbufferedCharacterStream<ChunkedStream<u16>> {
    #[inline]
    pub unsafe fn destroy_chunked_stream(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        self.byte_stream.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<ExternalSourceStream>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        self.m().byte_stream = ChunkedStream::<u16>::new(args);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            self.m().buffer_start = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p().cast();
            self.m().buffer_end = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p().cast();
            self.m().buffer_cursor = READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM.p().cast();
            return false;
        }
        self.m().buffer_start = range.start;
        self.m().buffer_end = range.end;
        self.m().buffer_cursor = self.buffer_start;
        // DCHECK(!range.unaligned_start());
        // DCHECK_LE(buffer_start, buffer_end);
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream: ChunkedStream::<u16>::new_copy(other.byte_stream.p()),
        };
        this.vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_CHUNKED_STREAM_VTABLE));
        this
    }
}

impl UnbufferedCharacterStream<ExternalStringStream<u16>> {
    #[inline]
    pub unsafe fn destroy_external_string_stream(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        self.byte_stream.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Tagged<ExternalTwoByteString>, args_2: usize, args_3: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        self.m().byte_stream = ExternalStringStream::<u16>::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            self.m().buffer_start = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p().cast();
            self.m().buffer_end = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p().cast();
            self.m().buffer_cursor = READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM.p().cast();
            return false;
        }
        self.m().buffer_start = range.start;
        self.m().buffer_end = range.end;
        self.m().buffer_cursor = self.buffer_start;
        // DCHECK(!range.unaligned_start());
        // DCHECK_LE(buffer_start, buffer_end);
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self {
            base: Utf16CharacterStream::new(),
            byte_stream: ExternalStringStream::new_copy(other.byte_stream.p()),
        };
        this.vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE));
        this
    }
}

impl<T: Copy> UnbufferedCharacterStream<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Utf16CharacterStream::destroy(self); }

    #[inline]
    pub unsafe fn can_access_heap<const N: bool>(&self) -> bool { N }

    #[inline]
    pub unsafe fn can_be_cloned<const N: bool>(&self) -> bool { N }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>
    where
        Self: NewCopy,
    {
        unique_ptr::with_ptr(
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), <Self as NewCopy>::new_copy(self.p()))
                .cast(),
        )
    }
}

impl UnbufferedCharacterStream<SharedSourceStream<u16>> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<UnbufferedCharacterStreamVtable<SharedSourceStream<u16>>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<u16>, args_2: usize, args_3: Ptr<AtomicBool>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE));
        self.m().byte_stream = SharedSourceStream::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            self.m().buffer_start = READ_BLOCK_EMPTY_BUFFER_SHARED_SOURCE_STREAM.p().cast();
            self.m().buffer_end = READ_BLOCK_EMPTY_BUFFER_SHARED_SOURCE_STREAM.p().cast();
            self.m().buffer_cursor = READ_BLOCK_EMPTY_BUFFER_SHARED_SOURCE_STREAM.p().cast();
            return false;
        }
        self.m().buffer_start = range.start;
        self.m().buffer_end = range.end;
        self.m().buffer_cursor = self.buffer_start;
        // DCHECK(!range.unaligned_start());
        // DCHECK_LE(buffer_start, buffer_end);
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: Utf16CharacterStream::new(), byte_stream: other.byte_stream };
        this.vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE));
        this
    }
}

impl UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>> {
    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Handle_2<SeqTwoByteString>, args_2: usize, args_3: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE));
        self.m().byte_stream = OnHeapStream::<u16, SeqTwoByteString>::new(args, args_2, args_3);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let mut no_gc = DisallowGarbageCollection::new();
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats(), no_gc.p());
        if range.length() == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            self.m().buffer_start = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p().cast();
            self.m().buffer_end = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p().cast();
            self.m().buffer_cursor = READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM.p().cast();
            return false;
        }
        self.m().buffer_start = range.start;
        self.m().buffer_end = range.end;
        self.m().buffer_cursor = self.buffer_start;
        // DCHECK(!range.unaligned_start());
        // DCHECK_LE(buffer_start, buffer_end);
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this =
            Self { base: Utf16CharacterStream::new(), byte_stream: OnHeapStream::new_copy(other.byte_stream.p()) };
        this.vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE));
        this
    }
}

impl UnbufferedCharacterStream<TestingStream<u16>> {
    #[inline]
    pub unsafe fn construct(&self, pos: usize, args: Ptr<u16>, args_2: usize) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE));
        self.m().byte_stream = TestingStream::new(args, args_2);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            // We should not set the buffer pointers to nullptr to avoid undefined
            // behavior, for example when incrementing buffer_cursor. So instead use
            // this static array.
            self.m().buffer_start = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p().cast();
            self.m().buffer_end = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p().cast();
            self.m().buffer_cursor = READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM.p().cast();
            return false;
        }
        self.m().buffer_start = range.start;
        self.m().buffer_end = range.end;
        self.m().buffer_cursor = self.buffer_start;
        // DCHECK(!range.unaligned_start());
        // DCHECK_LE(buffer_start, buffer_end);
        true
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: Utf16CharacterStream::new(), byte_stream: other.byte_stream };
        this.vptr = Ptr::new(rt::table!(UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE));
        this
    }
}

/// We should not set the buffer pointers to nullptr to avoid undefined
/// behavior, for example when incrementing buffer_cursor. So instead use
/// this static array.
pub static READ_BLOCK_EMPTY_BUFFER_TESTING_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_SHARED_SOURCE_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_CHUNKED_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_ON_HEAP_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

pub static READ_BLOCK_EMPTY_BUFFER_EXTERNAL_STRING_STREAM: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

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
    type_info: ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<ChunkedStream<u16>> {
        destroy: |p0| unsafe { (*p0).destroy_chunked_stream() },
        delete: |p0| unsafe {
            (*p0).destroy_chunked_stream();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ ChunkedStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ CHUNKED_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_EXTERNAL_STRING_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<ExternalStringStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<ExternalStringStream<u16>> {
        destroy: |p0| unsafe { (*p0).destroy_external_string_stream() },
        delete: |p0| unsafe {
            (*p0).destroy_external_string_stream();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ ExternalStringStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ EXTERNAL_STRING_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_ON_HEAP_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<OnHeapStream<u16, SeqTwoByteString>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<OnHeapStream<u16, SeqTwoByteString>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe {
            (*p0).can_be_cloned::<{ OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }>()
        },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_SHARED_SOURCE_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<SharedSourceStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<SharedSourceStream<u16>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ SharedSourceStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ SHARED_SOURCE_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub static UNBUFFERED_CHARACTER_STREAM_TESTING_STREAM_VTABLE: rt::Const<(
    rt::VTable<UnbufferedCharacterStreamVtable<TestingStream<u16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnbufferedCharacterStreamVtable::<TestingStream<u16>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        can_be_cloned: |p0| unsafe { (*p0).can_be_cloned::<{ TestingStream::<u16>::CAN_BE_CLONED }>() },
        clone: |p0| unsafe { (*p0).clone() },
        can_access_heap: |p0| unsafe { (*p0).can_access_heap::<{ TESTING_STREAM_CAN_ACCESS_HEAP }>() },
        read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
    },
},));

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

rt::forward!(UnbufferedCharacterStream<ChunkedStream<u16>> as NewCopy: new_copy(other: Ptr<UnbufferedCharacterStream<ChunkedStream<u16>>>) -> Self = Self::new_copy);
rt::forward!(UnbufferedCharacterStream<ExternalStringStream<u16>> as NewCopy: new_copy(other: Ptr<UnbufferedCharacterStream<ExternalStringStream<u16>>>) -> Self = Self::new_copy);
rt::forward!(UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>> as NewCopy: new_copy(other: Ptr<UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>>) -> Self = Self::new_copy);
rt::forward!(UnbufferedCharacterStream<SharedSourceStream<u16>> as NewCopy: new_copy(other: Ptr<UnbufferedCharacterStream<SharedSourceStream<u16>>>) -> Self = Self::new_copy);
rt::forward!(UnbufferedCharacterStream<TestingStream<u16>> as NewCopy: new_copy(other: Ptr<UnbufferedCharacterStream<TestingStream<u16>>>) -> Self = Self::new_copy);

/// Provides an unbuffered utf-16 view on the bytes from the underlying
/// ByteStream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatingCharacterStream {
    pub base: UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(RelocatingCharacterStream, base: UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>);

impl RelocatingCharacterStream {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        pos: usize,
        args: Handle_2<SeqTwoByteString>,
        args_2: usize,
        args_3: usize,
    ) {
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::construct(self, pos, args, args_2, args_3);
        self.m().vptr = Ptr::new(rt::table!(RELOCATING_CHARACTER_STREAM_VTABLE));
        self.m().isolate = isolate;
        isolate.main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::update_buffer_pointers_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_buffer_pointers_callback_plain), self.p().cast());
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy(self);
    }

    #[inline]
    pub unsafe fn update_buffer_pointers_callback(stream: Ptr<rt::c_void>) {
        stream.cast::<Self>().update_buffer_pointers();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_buffer_pointers_callback_plain(p0: *mut rt::c_void) {
        Self::update_buffer_pointers_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn update_buffer_pointers(&self) {
        let mut no_gc = DisallowGarbageCollection::new();
        let range = self.byte_stream.get_data_at(self.buffer_pos, self.runtime_call_stats(), no_gc.p());
        if range.start != self.buffer_start {
            self.m().buffer_cursor = range.start.offset(rt::ptr_diff(self.buffer_cursor, self.buffer_start));
            self.m().buffer_start = range.start;
            self.m().buffer_end = range.end;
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
        type_info: ptr::null(),
        slots: RelocatingCharacterStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            can_be_cloned: |p0| unsafe {
                Ptr::new(p0 as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>)
                    .can_be_cloned::<{ OnHeapStream::<u16, SeqTwoByteString>::CAN_BE_CLONED }>()
            },
            clone: |p0| unsafe {
                (*Ptr::new(p0 as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>)).clone()
            },
            can_access_heap: |p0| unsafe {
                Ptr::new(p0 as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>)
                    .can_access_heap::<{ CAN_ACCESS_HEAP }>()
            },
            read_block: |p0, p1| unsafe {
                Ptr::new(p0 as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>).read_block(p1)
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
    pub vptr: Ptr<rt::Table>,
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
    pub buffer_start: Ptr<u16>,
    pub buffer_cursor: Ptr<u16>,
    pub buffer_end: Ptr<u16>,
    pub buffer_pos: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub has_parser_error: bool,
    /// Fixed sized buffer that this class reads from.
    /// The base class' buffer_start should always point to buffer.
    pub buffer: [u16; BufferedUtf16CharacterStream::BUFFER_SIZE],
}

impl BufferedUtf16CharacterStream {
    #[inline]
    pub unsafe fn destroy(&self) { Utf16CharacterStream::destroy(self); }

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
        type_info: ptr::null(),
        slots: BufferedUtf16CharacterStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            clone: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
            fill_buffer: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::derives!(BufferedUtf16CharacterStream as Utf16CharacterStream);

impl BufferedUtf16CharacterStream {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_UTF16_CHARACTER_STREAM_VTABLE));
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::with_buffer_start(
            self.buffer.p().cast(),
            self.buffer.p().cast(),
            self.buffer.p().cast(),
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(BUFFERED_UTF16_CHARACTER_STREAM_VTABLE));
    }

    pub unsafe fn read_block(&self, position: usize) -> bool {
        rt::dcheck!(self.buffer_start == self.buffer.p().cast());
        self.m().buffer_pos = position;
        self.m().buffer_cursor = self.buffer.p().cast();
        self.m().buffer_end =
            self.buffer.p().cast::<u16>().add(self.p().cast::<Utf8ExternalStreamingStream>().fill_buffer(position));
        rt::dcheck!(Utf16CharacterStream::pos(self) == position);
        rt::dcheck!(self.buffer_end <= self.buffer_start.add(Self::BUFFER_SIZE));
        self.buffer_cursor < self.buffer_end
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
    pub vptr: Ptr<rt::Table>,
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
    pub buffer_start: Ptr<u16>,
    pub buffer_cursor: Ptr<u16>,
    pub buffer_end: Ptr<u16>,
    pub buffer_pos: usize,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub has_parser_error: bool,
    pub buffer: [u16; Windows1252CharacterStream::BUFFER_SIZE],
    pub byte_stream: ChunkedStream<u8>,
}

impl Windows1252CharacterStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.byte_stream.destroy();
        Utf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, pos: usize, source_stream: Ptr<ExternalSourceStream>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(WINDOWS1252_CHARACTER_STREAM_VTABLE));
        self.m().byte_stream = ChunkedStream::<u8>::new(source_stream);
        self.m().buffer_pos = pos;
    }

    #[inline]
    pub unsafe fn can_be_cloned(&self) -> bool { ChunkedStream::<u16>::CAN_BE_CLONED }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        check!(self.can_be_cloned(), c"can_be_cloned()");
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct_copy(self.p());
        unique_ptr::with_ptr(p.cast())
    }

    #[inline]
    pub unsafe fn read_block(&self, position: usize) -> bool {
        self.m().buffer_pos = position;
        self.m().buffer_start = self.buffer[0].p();
        self.m().buffer_cursor = self.buffer_start;
        let range = self.byte_stream.get_data_at(position, self.runtime_call_stats());
        if range.length() == 0 {
            self.m().buffer_end = self.buffer_start;
            return false;
        }
        let length = Self::BUFFER_SIZE.min(range.length());
        transform_u16(range.start, range.start.add(length), self.buffer[0].p(), |c: u8| {
            *WINDOWS1252_TO_UC16.p().cast::<u16>().offset(c as isize)
        });
        self.m().buffer_end = self.buffer.p().cast::<u16>().add(length);
        true
    }

    #[inline]
    pub unsafe fn can_access_heap(&self) -> bool { CHUNKED_STREAM_CAN_ACCESS_HEAP }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<Utf16CharacterStream>().m() = Utf16CharacterStream::new();
        self.m().vptr = Ptr::new(rt::table!(WINDOWS1252_CHARACTER_STREAM_VTABLE));
        self.m().byte_stream = ChunkedStream::<u8>::new_copy(other.byte_stream.p());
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
        type_info: ptr::null(),
        slots: Windows1252CharacterStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            can_be_cloned: |p0| unsafe { (*p0).can_be_cloned() },
            clone: |p0| unsafe { (*p0).clone() },
            can_access_heap: |p0| unsafe { (*p0).can_access_heap() },
            read_block: |p0, p1| unsafe { (*p0).read_block(p1) },
        },
    },));

rt::derives!(Windows1252CharacterStream as Utf16CharacterStream);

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
    pub source_stream: Ptr<ExternalSourceStream>,
}

rt::derives!(Utf8ExternalStreamingStream, base: BufferedUtf16CharacterStream);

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
    pub data: UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
    pub length: usize,
    pub start: StreamPosition,
}

impl Utf8ExternalStreamingStreamChunk {
    #[inline]
    pub unsafe fn new(data: Ptr<u8>, length: usize, start: StreamPosition) -> Self {
        Self { data: UniquePtrArray::with_ptr(data), length, start }
    }
}

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn construct(&self, source_stream: Ptr<ExternalSourceStream>) {
        BufferedUtf16CharacterStream::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTF8_EXTERNAL_STREAMING_STREAM_VTABLE));
        self.m().chunks =
            make_shared::<vector<Utf8ExternalStreamingStreamChunk, allocator<Utf8ExternalStreamingStreamChunk>>>();
        self.m().current = Utf8ExternalStreamingStreamPosition {
            chunk_no: 0,
            pos: StreamPosition { bytes: 0, chars: 0, incomplete_char: 0, state: Utf8DfaDecoder::ACCEPT },
        };
        self.m().source_stream = source_stream;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.chunks.destroy();
        BufferedUtf16CharacterStream::destroy(self);
    }

    #[inline]
    pub unsafe fn can_access_heap(&self) -> bool { false }

    #[inline]
    pub unsafe fn can_be_cloned(&self) -> bool { true }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct_copy(self.p());
        unique_ptr::with_ptr(p.cast())
    }
}

impl Utf8ExternalStreamingStreamChunk {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { data: UniquePtrArray::new_move(other.data.p()), length: other.length, start: other.start }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy(); }
}

impl Utf8ExternalStreamingStream {
    #[inline]
    pub unsafe fn construct_copy(&self, source_stream: Ptr<Self>) {
        BufferedUtf16CharacterStream::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTF8_EXTERNAL_STREAMING_STREAM_VTABLE));
        self.m().chunks = shared_ptr::new_copy(source_stream.chunks);
        self.m().current = Utf8ExternalStreamingStreamPosition {
            chunk_no: 0,
            pos: StreamPosition { bytes: 0, chars: 0, incomplete_char: 0, state: Utf8DfaDecoder::ACCEPT },
        };
        self.m().source_stream = Ptr::null();
    }

    #[inline]
    pub unsafe fn get_chunk(&self, chunk_no: usize) -> Ptr<Utf8ExternalStreamingStreamChunk> {
        self.chunks.deref().index_mut(chunk_no)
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
        type_info: ptr::null(),
        slots: Utf8ExternalStreamingStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            can_be_cloned: |p0| unsafe { (*p0).can_be_cloned() },
            clone: |p0| unsafe { (*p0).clone() },
            can_access_heap: |p0| unsafe { (*p0).can_access_heap() },
            read_block: |p0, p1| unsafe { Ptr::new(p0 as *mut BufferedUtf16CharacterStream).read_block(p1) },
            fill_buffer: |p0, p1| unsafe { (*p0).fill_buffer(p1) },
        },
    },));

rt::forward!(Utf8ExternalStreamingStreamChunk as NewWithZone<Ptr<Utf8ExternalStreamingStreamChunk>, false, (), (), (), false>: new(other: Ptr<Utf8ExternalStreamingStreamChunk>) -> Self = Self::new_move);

impl Utf8ExternalStreamingStream {
    /// Within the current chunk, skip forward from current towards position.
    pub unsafe fn skip_to_position(&self, position: usize) -> bool {
        rt::dcheck!(self.current.pos.chars <= position); // We can only skip forward.
        // Already there? Then return immediately.
        if self.current.pos.chars == position {
            return true;
        }
        let chunk = self.get_chunk(self.current.chunk_no);
        rt::dcheck!(self.current.pos.bytes >= chunk.start.bytes);
        let mut state = chunk.start.state;
        let mut incomplete_char = chunk.start.incomplete_char;
        let it = self.current.pos.bytes.wrapping_sub(chunk.start.bytes);
        let mut cursor = chunk.data.get().add(it);
        let end = chunk.data.get().add(chunk.length);
        let mut chars = self.current.pos.chars;
        if self.current.pos.bytes < 3 && chars == 0 {
            while cursor < end {
                let t = Utf8::value_of_incremental(cursor.p(), state.p(), incomplete_char.p());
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
            let t = Utf8::value_of_incremental(cursor.p(), state.p(), incomplete_char.p());
            if t != Utf8::INCOMPLETE {
                chars = chars.wrapping_add(1);
                if t > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    chars = chars.wrapping_add(1);
                }
            }
        }
        self.m().current.pos.bytes = chunk.start.bytes.wrapping_add(rt::ptr_diff(cursor, chunk.data.get()) as usize);
        self.m().current.pos.chars = chars;
        self.m().current.pos.incomplete_char = incomplete_char;
        self.m().current.pos.state = state;
        self.m().current.chunk_no = self.current.chunk_no.wrapping_add((cursor == end) as usize);
        self.current.pos.chars == position
    }

    /// Within the current chunk, fill the buffer (while it has capacity).
    pub unsafe fn fill_buffer_from_current_chunk(&self) {
        // DCHECK_LT(current.chunk_no, chunks->size());
        rt::dcheck!(self.buffer_start == self.buffer_cursor);
        rt::dcheck!(self.buffer_end.add(1) < self.buffer_start.add(BufferedUtf16CharacterStream::BUFFER_SIZE));
        let chunk = self.get_chunk(self.current.chunk_no);
        // The buffer is writable, but buffer*_ members are const. So we get a
        // non-const pointer into buffer that points to the same char as buffer_end.
        let mut output_cursor = self.buffer.p().cast::<u16>().offset(rt::ptr_diff(self.buffer_end, self.buffer_start));
        rt::dcheck!(output_cursor == self.buffer_end);
        let mut state = self.current.pos.state;
        let mut incomplete_char = self.current.pos.incomplete_char;
        // If the current chunk is the last (empty) chunk we'll have to process
        // any left-over, partial characters.
        if chunk.length == 0 {
            let t = Utf8::value_of_incremental_finish(state.p());
            if t != Utf8::BUFFER_EMPTY {
                rt::dcheck!(t == Utf8::BAD_CHAR);
                *output_cursor.m() = t as u16;
                self.m().buffer_end = self.buffer_end.add(1);
                self.m().current.pos.chars = self.current.pos.chars.wrapping_add(1);
                self.m().current.pos.incomplete_char = 0;
                self.m().current.pos.state = state;
            }
            return;
        }
        let it = self.current.pos.bytes.wrapping_sub(chunk.start.bytes);
        let mut cursor = chunk.data.get().add(it);
        let end = chunk.data.get().add(chunk.length);
        // Deal with possible BOM.
        if self.current.pos.bytes < 3 && self.current.pos.chars == 0 {
            while cursor < end {
                let t = Utf8::value_of_incremental(cursor.p(), state.p(), incomplete_char.p());
                if t < UTF8_BOM {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v.m() = t as u16; // The most frequent case.
                } else if t == Utf8::INCOMPLETE {
                    continue;
                } else if t == UTF8_BOM {
                    // BOM detected at beginning of the stream. Don't copy it.
                } else if t <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v.m() = t as u16;
                } else {
                    let v = output_cursor;
                    output_cursor = v.add(1);
                    *v.m() = Utf16::lead_surrogate(t);
                    let v_2 = output_cursor;
                    output_cursor = v_2.add(1);
                    *v_2.m() = Utf16::trail_surrogate(t);
                }
                break;
            }
        }
        let max_buffer_end = self.buffer_start.add(BufferedUtf16CharacterStream::BUFFER_SIZE);
        while cursor < end && output_cursor.add(1) < max_buffer_end {
            let t = Utf8::value_of_incremental(cursor.p(), state.p(), incomplete_char.p());
            if t <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                let v = output_cursor;
                output_cursor = v.add(1);
                *v.m() = t as u16; // The most frequent case.
            } else if t == Utf8::INCOMPLETE {
                continue;
            } else {
                let v = output_cursor;
                output_cursor = v.add(1);
                *v.m() = Utf16::lead_surrogate(t);
                let v_2 = output_cursor;
                output_cursor = v_2.add(1);
                *v_2.m() = Utf16::trail_surrogate(t);
            }
            // Fast path for ascii sequences.
            let remaining = rt::ptr_diff(end, cursor) as usize;
            let max_buffer = rt::ptr_diff(max_buffer_end, output_cursor) as usize;
            let max_length = remaining.min(max_buffer) as i32;
            rt::dcheck!(state == Utf8DfaDecoder::ACCEPT);
            let ascii_length = non_ascii_start(cursor, max_length as u32) as i32;
            copy_chars_u8_u16_2(output_cursor.raw(), cursor.raw(), ascii_length as usize);
            cursor = cursor.offset(ascii_length as isize);
            output_cursor = output_cursor.offset(ascii_length as isize);
        }
        self.m().current.pos.bytes = chunk.start.bytes.wrapping_add(rt::ptr_diff(cursor, chunk.data.get()) as usize);
        self.m().current.pos.chars =
            self.current.pos.chars.wrapping_add(rt::ptr_diff(output_cursor, self.buffer_end) as usize);
        self.m().current.pos.incomplete_char = incomplete_char;
        self.m().current.pos.state = state;
        self.m().current.chunk_no = self.current.chunk_no.wrapping_add((cursor == end) as usize);
        self.m().buffer_end = output_cursor;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Fetch a new chunk (assuming current is at the end of the current data).
    pub unsafe fn fetch_chunk(&self) -> bool {
        // DCHECK_EQ(current.chunk_no, chunks->size());
        // DCHECK(chunks->empty() || chunks->back().length != 0);
        // Clone Utf8ExternalStreamingStreams have a null source stream, and
        // therefore can't fetch any new data.
        rt::dcheck!(!self.source_stream.is_null());
        // Utf8ExternalStreamingStreams that have been cloned are not allowed to fetch
        // any more.
        // DCHECK_EQ(chunks.use_count(), 1);
        check_le!(
            self.current.pos.bytes,
            String::MAX_LENGTH as usize,
            c"current_.pos.bytes <= static_cast<size_t>(v8::String::kMaxLength)"
        );
        let mut chunk: Ptr<u8> = Ptr::null();
        let mut length = self.source_stream.get_more_data(chunk.p());
        // We can't handle more data than the max string length.
        check_le!(
            length,
            (String::MAX_LENGTH as usize).wrapping_sub(self.current.pos.bytes),
            c"length <= static_cast<size_t>(v8::String::kMaxLength) - current_.pos.bytes"
        );
        self.chunks.emplace_back_stream_position(chunk.p(), length.p(), self.current.pos.p());
        length > 0
    }

    /// Search through the chunks and set current to point to the given position.
    /// (This call is potentially expensive.)
    pub unsafe fn search_position(&self, position: usize) {
        // If current already points to the right position, we're done.
        //
        // This is expected to be the common case, since we typically call
        // fill_buffer right after the current buffer.
        if self.current.pos.chars == position {
            return;
        }
        // No chunks. Fetch at least one, so we can assume !chunks->empty() below.
        if self.chunks.empty() {
            rt::dcheck!(self.current.chunk_no == 0);
            rt::dcheck!(self.current.pos.bytes == 0);
            rt::dcheck!(self.current.pos.chars == 0);
            self.fetch_chunk();
        }
        // Search for the last chunk whose start position is less or equal to
        // position.
        let mut chunk_no = self.chunks.size().wrapping_sub(1);
        while chunk_no > 0 && self.get_chunk(chunk_no).start.chars > position {
            chunk_no -= 1;
        }
        // Did we find the terminating (zero-length) chunk? Then we're seeking
        // behind the end of the data, and position does not exist.
        // Set current to point to the terminating chunk.
        if self.get_chunk(chunk_no).length == 0 {
            self.m().current = Utf8ExternalStreamingStreamPosition { chunk_no, pos: self.get_chunk(chunk_no).start };
            return;
        }
        // Did we find the non-last chunk? Then our position must be within chunk_no.
        if chunk_no.wrapping_add(1) < self.chunks.size() {
            // Fancy-pants optimization for ASCII chunks within a utf-8 stream.
            // (Many web sites declare utf-8 encoding, but use only (or almost only) the
            //  ASCII subset for their JavaScript sources. We can exploit this, by
            //  checking whether the # bytes in a chunk are equal to the # chars, and if
            //  so avoid the expensive skip_to_position.)
            let ascii_only_chunk = self.get_chunk(chunk_no).start.incomplete_char == 0
                && self.get_chunk(chunk_no).start.state == Utf8DfaDecoder::ACCEPT
                && self
                    .get_chunk(chunk_no.wrapping_add(1))
                    .start
                    .bytes
                    .wrapping_sub(self.get_chunk(chunk_no).start.bytes)
                    == self
                        .get_chunk(chunk_no.wrapping_add(1))
                        .start
                        .chars
                        .wrapping_sub(self.get_chunk(chunk_no).start.chars);
            if ascii_only_chunk {
                let skip = position.wrapping_sub(self.get_chunk(chunk_no).start.chars);
                self.m().current = Utf8ExternalStreamingStreamPosition {
                    chunk_no,
                    pos: StreamPosition {
                        bytes: self.get_chunk(chunk_no).start.bytes.wrapping_add(skip),
                        chars: self.get_chunk(chunk_no).start.chars.wrapping_add(skip),
                        incomplete_char: 0,
                        state: Utf8DfaDecoder::ACCEPT,
                    },
                };
            } else {
                self.m().current =
                    Utf8ExternalStreamingStreamPosition { chunk_no, pos: self.get_chunk(chunk_no).start };
                self.skip_to_position(position);
            }
            // Since position was within the chunk, skip_to_position should have found
            // something.
            rt::dcheck!(position == self.current.pos.chars);
            return;
        }
        // What's left: We're in the last, non-terminating chunk. Our position
        // may be in the chunk, but it may also be in 'future' chunks, which we'll
        // have to obtain.
        // DCHECK_EQ(chunk_no, chunks->size() - 1);
        self.m().current = Utf8ExternalStreamingStreamPosition { chunk_no, pos: self.get_chunk(chunk_no).start };
        let mut have_more_data = true;
        let mut found = self.skip_to_position(position);
        while have_more_data && !found {
            // DCHECK_EQ(current.chunk_no, chunks->size());
            have_more_data = self.fetch_chunk();
            found = have_more_data && self.skip_to_position(position);
        }
        // We'll return with a postion != the desired position only if we're out
        // of data. In that case, we'll point to the terminating chunk.
        rt::dcheck!(found == (self.current.pos.chars == position));
        // DCHECK_EQ(have_more_data, chunks->back().length != 0);
        rt::dcheck!(!!found || !have_more_data);
        // DCHECK_IMPLIES(!found, current.chunk_no == chunks->size() - 1);
    }

    pub unsafe fn fill_buffer(&self, position: usize) -> usize {
        self.m().buffer_cursor = self.buffer.p().cast();
        self.m().buffer_end = self.buffer.p().cast();
        self.search_position(position);
        let mut out_of_data = self.current.chunk_no != self.chunks.size()
            && self.get_chunk(self.current.chunk_no).length == 0
            && self.current.pos.incomplete_char == 0;
        if out_of_data {
            return 0;
        }
        // Fill the buffer, until we have at least one char (or are out of data).
        // (The embedder might give us 1-byte blocks within a utf-8 char, so we
        //  can't guarantee progress with one chunk. Thus we iterate.)
        while !out_of_data && self.buffer_cursor == self.buffer_end {
            // At end of current data, but there might be more? Then fetch it.
            if self.current.chunk_no == self.chunks.size() {
                out_of_data = !self.fetch_chunk();
            }
            self.fill_buffer_from_current_chunk();
        }
        rt::dcheck!(
            self.current.pos.chars.wrapping_sub(position) == rt::ptr_diff(self.buffer_end, self.buffer_cursor) as usize
        );
        rt::ptr_diff(self.buffer_end, self.buffer_cursor) as usize
    }
}

impl ScannerStream {
    // ----------------------------------------------------------------------------
    // ScannerStream: Create stream instances.

    pub unsafe fn for_(isolate: Ptr<Isolate>, data: Handle_2<string::String>) -> Ptr<Utf16CharacterStream> {
        Self::for_with_start_pos(isolate, data, 0, data.length() as i32)
    }

    pub unsafe fn for_with_start_pos(
        isolate: Ptr<Isolate>,
        mut data: Handle_2<string::String>,
        start_pos: i32,
        end_pos: i32,
    ) -> Ptr<Utf16CharacterStream> {
        check_ge!(start_pos, 0, c"start_pos >= 0");
        check_le!(start_pos, end_pos, c"start_pos <= end_pos");
        check_le_3!(end_pos, data.length(), c"end_pos <= data->length()");
        let mut start_offset: usize = 0;
        if is_sliced_string_heap_object(data.deref().base) {
            let string = cast::<SlicedString, string::String, _, Tagged<SlicedString>>(data.deref());
            start_offset = (*string.arrow()).offset() as usize;
            let parent = string.parent();
            if is_thin_string_heap_object(parent.base) {
                parent.assign::<InternalizedString, _>(
                    cast::<ThinString, string::String, _, Tagged<ThinString>>(parent).actual(),
                );
            }
            data = handle::<_, Handle_2<string::String>>(parent, isolate);
        } else {
            data = string::String::flatten_isolate_string_handle(isolate, data, AllocationType::Young);
        }
        if is_external_one_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<BufferedCharacterStream<ExternalStringStream<u8>>>())
                .cast::<BufferedCharacterStream<ExternalStringStream<u8>>>();
            p.construct(
                start_pos as usize,
                cast::<ExternalOneByteString, string::String, _, _>(data.deref()),
                start_offset,
                end_pos as usize,
            );
            p.cast()
        } else if is_external_two_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<UnbufferedCharacterStream<ExternalStringStream<u16>>>())
                .cast::<UnbufferedCharacterStream<ExternalStringStream<u16>>>();
            p.construct(
                start_pos as usize,
                cast::<ExternalTwoByteString, string::String, _, _>(data.deref()),
                start_offset,
                end_pos as usize,
            );
            p.cast()
        } else if is_seq_one_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<BufferedCharacterStream<OnHeapStream<u8>>>())
                .cast::<BufferedCharacterStream<OnHeapStream<u8>>>();
            p.construct(
                start_pos as usize,
                cast::<SeqOneByteString, string::String, _, _>(data),
                start_offset,
                end_pos as usize,
            );
            p.cast()
        } else if is_seq_two_byte_string_heap_object(data.deref().base) {
            let p = rt::operator_new(size_of::<RelocatingCharacterStream>()).cast::<RelocatingCharacterStream>();
            p.construct(
                isolate,
                start_pos as usize,
                cast::<SeqTwoByteString, string::String, _, _>(data),
                start_offset,
                end_pos as usize,
            );
            p.cast()
        } else {
            unreachable!()
        }
    }

    /// For several threads that read one source at the same time, which has to
    /// stay where it is. The stream ends early when {stop} becomes true.
    pub unsafe fn for_shared_source(
        source: Vector<u8>,
        stop: Ptr<AtomicBool>,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_buffered_character_stream(0, source.begin(), source.size(), stop)).0,
        ))
    }

    pub unsafe fn for_shared_source_u16(
        source: Vector<u16>,
        stop: Ptr<AtomicBool>,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_unbuffered_character_stream(0, source.begin(), source.size(), stop)).0,
        ))
    }

    pub unsafe fn for_testing(data: Ptr<i8>) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        Self::for_testing_with_length(data, rt::strlen(data))
    }

    pub unsafe fn for_testing_with_length(
        mut data: Ptr<i8>,
        length: usize,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        if data.is_null() {
            rt::dcheck!(length == 0);
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = NON_NULL_EMPTY_STRING.p().cast();
        }
        let p = rt::operator_new(size_of::<BufferedCharacterStream<TestingStream<u8>>>())
            .cast::<BufferedCharacterStream<TestingStream<u8>>>();
        p.construct(0, data.cast(), length);
        unique_ptr::with_ptr(p.cast())
    }
}

/// We don't want to pass in a null pointer into the character stream,
/// because then the one-past-the-end pointer is undefined, so instead pass
/// through this static array.
pub static NON_NULL_EMPTY_STRING: rt::Const<[i8; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn for_testing_u16(
        mut data: Ptr<u16>,
        length: usize,
    ) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
        if data.is_null() {
            rt::dcheck!(length == 0);
            // We don't want to pass in a null pointer into the character stream,
            // because then the one-past-the-end pointer is undefined, so instead pass
            // through this static array.
            data = NON_NULL_EMPTY_UINT16_T_STRING.p().cast();
        }
        let p = rt::operator_new(size_of::<UnbufferedCharacterStream<TestingStream<u16>>>())
            .cast::<UnbufferedCharacterStream<TestingStream<u16>>>();
        p.construct(0, data, length);
        unique_ptr::with_ptr(p.cast())
    }
}

/// We don't want to pass in a null pointer into the character stream,
/// because then the one-past-the-end pointer is undefined, so instead pass
/// through this static array.
pub static NON_NULL_EMPTY_UINT16_T_STRING: rt::Const<[u16; 1]> = rt::Const::new(rt::zeroed());

impl ScannerStream {
    pub unsafe fn for_external_source_stream_base(
        source_stream: Ptr<ExternalSourceStreamBase>,
        encoding: StreamedSourceEncoding,
    ) -> Ptr<Utf16CharacterStream> {
        match encoding {
            StreamedSourceEncoding::TWO_BYTE => {
                let p = rt::operator_new(size_of::<UnbufferedCharacterStream<ChunkedStream<u16>>>())
                    .cast::<UnbufferedCharacterStream<ChunkedStream<u16>>>();
                p.construct(0, source_stream.cast());
                p.cast()
            }
            StreamedSourceEncoding::ONE_BYTE => {
                let p = rt::operator_new(size_of::<BufferedCharacterStream<ChunkedStream<u8>>>())
                    .cast::<BufferedCharacterStream<ChunkedStream<u8>>>();
                p.construct(0, source_stream.cast());
                p.cast()
            }
            StreamedSourceEncoding::WINDOWS_1252 => {
                let p = rt::operator_new(size_of::<Windows1252CharacterStream>()).cast::<Windows1252CharacterStream>();
                p.construct(0, source_stream.cast());
                p.cast()
            }
            StreamedSourceEncoding::UTF8 => {
                let p =
                    rt::operator_new(size_of::<Utf8ExternalStreamingStream>()).cast::<Utf8ExternalStreamingStream>();
                p.construct(source_stream.cast());
                p.cast()
            }
            StreamedSourceEncoding::FLEXIBLE_UTF16 => {
                let p = rt::operator_new(size_of::<FlexibleUnbufferedCharacterStream>())
                    .cast::<FlexibleUnbufferedCharacterStream>();
                p.construct(0, source_stream.cast());
                p.cast()
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/parsing/scanner_character_streams.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-character-streams.cc, src/parsing/scanner-character-streams.h
// What libv8.so has in another form than src/parsing/scanner_character_streams.rs, or alone.

use super::*;
use crate::include::v8_primitive::ExternalStringResourceBaseVtable;
use crate::include::v8_script::{ExternalSourceStreamVtable, FlexibleExternalSourceStreamVtable};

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
        ((**(this.resource as *const *const ExternalStringResourceBaseVtable)).lock)(this.resource);
        this
    }

    /// Copying a lock increases the locking depth.
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let this = Self { resource: (*other).resource };
        ((**(this.resource as *const *const ExternalStringResourceBaseVtable)).lock)(this.resource);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).resource as *const *const ExternalStringResourceBaseVtable)).unlock)((*this).resource);
    }
}

impl ChunkedStream<u8> {
    #[inline]
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length: usize = ((**((*this).source as *const *const ExternalSourceStreamVtable)).get_more_data)(
            (*this).source,
            &raw mut data,
        );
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
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: *const u8 = std::ptr::null::<u8>();
        let length: usize = ((**((*this).source as *const *const ExternalSourceStreamVtable)).get_more_data)(
            (*this).source,
            &raw mut data,
        );
        // We can't handle more data than the max string length.
        check_le!(
            length / size_of::<u16>(),
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        Self::process_chunk(this, data, position, length);
    }
}

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn fetch_chunk(this: *mut Self, position: usize, stats: *mut RuntimeCallStats) {
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk: FlexibleExternalSourceStreamChunk =
            ((**((*this).source as *const *const FlexibleExternalSourceStreamVtable)).get_next_chunk)((*this).source);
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

impl RelocatingCharacterStream {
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
            Some(Self::update_buffer_pointers_callback_c),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap((*this).isolate),
            Some(Self::update_buffer_pointers_callback_c),
            this as *mut rt::c_void,
        );
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy(
            this as *mut UnbufferedCharacterStream<OnHeapStream<u16, SeqTwoByteString>>,
        );
    }

    pub unsafe extern "C" fn update_buffer_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_buffer_pointers_callback(p0)
    }
}

impl Utf8ExternalStreamingStream {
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
        let mut length: usize = ((**((*this).source_stream as *const *const ExternalSourceStreamVtable)).get_more_data)(
            (*this).source_stream,
            &raw mut chunk,
        );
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
}

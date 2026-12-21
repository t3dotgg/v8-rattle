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
        let mut this = Self { resource: Ptr::null() };
        if is_external_one_byte_string_heap_object(string.base) {
            this.resource = cast::<ExternalOneByteString, ExternalString, _, Tagged<ExternalOneByteString>>(string)
                .resource()
                .cast();
        } else {
            this.resource = cast::<ExternalTwoByteString, ExternalString, _, Tagged<ExternalTwoByteString>>(string)
                .resource()
                .cast();
        }
        ((*this.resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).lock)(this.resource.raw());
        this
    }

    /// Copying a lock increases the locking depth.
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let this = Self { resource: other.resource };
        ((*this.resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).lock)(this.resource.raw());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        ((*self.resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).unlock)(self.resource.raw());
    }
}

impl ChunkedStream<u8> {
    #[inline]
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: Ptr<u8> = Ptr::null();
        let length: usize =
            ((*self.source.cast::<Ptr<ExternalSourceStreamVtable>>()).get_more_data)(self.source.raw(), data.p().raw());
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
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        // Cloned ChunkedStreams have a null source, and therefore can't fetch any
        // new data.
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut data: Ptr<u8> = Ptr::null();
        let length: usize =
            ((*self.source.cast::<Ptr<ExternalSourceStreamVtable>>()).get_more_data)(self.source.raw(), data.p().raw());
        // We can't handle more data than the max string length.
        check_le!(
            length / size_of::<u16>(),
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"length / sizeof(Char) <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        self.process_chunk(data, position, length);
    }
}

impl FlexibleUnbufferedCharacterStream {
    #[inline]
    pub unsafe fn fetch_chunk(&self, position: usize, stats: Ptr<RuntimeCallStats>) {
        check_le!(position, String::MAX_LENGTH as usize, c"position <= static_cast<size_t>(v8::String::kMaxLength)");
        let mut chunk: FlexibleExternalSourceStreamChunk = rt::same_bytes(((*self
            .source
            .cast::<Ptr<FlexibleExternalSourceStreamVtable>>())
        .get_next_chunk)(self.source.raw()));
        check_le!(
            chunk.length_in_characters,
            (String::MAX_LENGTH as usize).wrapping_sub(position),
            c"chunk.length_in_characters <= static_cast<size_t>(v8::String::kMaxLength) - position"
        );
        self.chunks.emplace_back_with_arg::<FlexibleExternalSourceStreamChunk, _>(chunk.p());
    }
}

impl RelocatingCharacterStream {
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
            Some(Self::update_buffer_pointers_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_buffer_pointers_callback_c), self.p().cast());
        UnbufferedCharacterStream::<OnHeapStream<u16, SeqTwoByteString>>::destroy(self);
    }

    pub unsafe extern "C" fn update_buffer_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_buffer_pointers_callback(Ptr::new(p0))
    }
}

impl Utf8ExternalStreamingStream {
    /// Fetch a new chunk (assuming current is at the end of the current data).
    pub unsafe fn fetch_chunk(&self) -> bool {
        // Clone Utf8ExternalStreamingStreams have a null source stream, and
        // therefore can't fetch any new data.
        // Utf8ExternalStreamingStreams that have been cloned are not allowed to fetch
        // any more.
        check_le!(
            self.current.pos.bytes,
            String::MAX_LENGTH as usize,
            c"current_.pos.bytes <= static_cast<size_t>(v8::String::kMaxLength)"
        );
        let mut chunk: Ptr<u8> = Ptr::null();
        let mut length: usize = ((*self.source_stream.cast::<Ptr<ExternalSourceStreamVtable>>()).get_more_data)(
            self.source_stream.raw(),
            chunk.p().raw(),
        );
        // We can't handle more data than the max string length.
        check_le!(
            length,
            (String::MAX_LENGTH as usize).wrapping_sub(self.current.pos.bytes),
            c"length <= static_cast<size_t>(v8::String::kMaxLength) - current_.pos.bytes"
        );
        self.chunks.emplace_back_stream_position(chunk.p(), length.p(), self.current.pos.p());
        length > 0
    }
}

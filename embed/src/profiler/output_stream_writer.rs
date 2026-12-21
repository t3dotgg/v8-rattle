// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/output-stream-writer.cc, src/profiler/output-stream-writer.h
// What libv8.so has in another form than src/profiler/output_stream_writer.rs, or alone.

use super::*;
use crate::include::v8_profiler::OutputStreamVtable;

impl OutputStreamWriter {
    #[inline]
    pub unsafe fn new(stream: Ptr<OutputStream>) -> Self {
        let mut this = Self {
            stream,
            chunk_size: ((*stream.cast::<Ptr<OutputStreamVtable>>()).get_chunk_size)(stream.raw()),
            chunk: rt::room!(UniqueArray<i8>),
            chunk_pos: 0,
            aborted: false,
        };
        UniqueArray::new_for_overwrite(this.chunk.p(), this.chunk_size as usize);
        this.chunk_pos = 0;
        this.aborted = false;
        this
    }

    #[inline]
    pub unsafe fn finalize(&self) {
        if self.aborted {
            return;
        }
        if self.chunk_pos != 0 {
            self.write_chunk();
        }
        // Writing the final chunk above may itself have been aborted by the
        // stream. v8::OutputStream guarantees that end_of_stream() is not called
        // once writing was aborted.
        if !self.aborted {
            ((*self.stream.cast::<Ptr<OutputStreamVtable>>()).end_of_stream)(self.stream.raw());
        }
    }

    #[inline]
    pub unsafe fn write_chunk(&self) {
        if self.aborted {
            return;
        }
        if matches!(
            WriteResult::from_raw(((*self.stream.cast::<Ptr<OutputStreamVtable>>()).write_ascii_chunk)(
                self.stream.raw(),
                self.chunk.begin().raw(),
                self.chunk_pos
            )),
            WriteResult::Abort
        ) {
            self.m().aborted = true;
        }
        self.m().chunk_pos = 0;
    }
}

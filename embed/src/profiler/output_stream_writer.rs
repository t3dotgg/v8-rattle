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
    pub unsafe fn new(stream: *mut OutputStream) -> Self {
        let mut this = Self {
            stream,
            chunk_size: ((**(stream as *const *const OutputStreamVtable)).get_chunk_size)(stream),
            chunk: rt::room!(UniqueArray<i8>),
            chunk_pos: 0,
            aborted: false,
        };
        <UniqueArray<i8>>::new_for_overwrite(&raw mut this.chunk, this.chunk_size as usize);
        this.chunk_pos = 0;
        this.aborted = false;
        this
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        if (*this).aborted {
            return;
        }
        if (*this).chunk_pos != 0 {
            Self::write_chunk(this);
        }
        // Writing the final chunk above may itself have been aborted by the
        // stream. v8::OutputStream guarantees that end_of_stream() is not called
        // once writing was aborted.
        if !(*this).aborted {
            ((**((*this).stream as *const *const OutputStreamVtable)).end_of_stream)((*this).stream);
        }
    }

    #[inline]
    pub unsafe fn write_chunk(this: *mut Self) {
        if (*this).aborted {
            return;
        }
        if matches!(
            WriteResult::from_raw(((**((*this).stream as *const *const OutputStreamVtable)).write_ascii_chunk)(
                (*this).stream,
                <UniqueArray<i8>>::begin(&raw const (*this).chunk),
                (*this).chunk_pos
            )),
            WriteResult::Abort
        ) {
            (*this).aborted = true;
        }
        (*this).chunk_pos = 0;
    }
}

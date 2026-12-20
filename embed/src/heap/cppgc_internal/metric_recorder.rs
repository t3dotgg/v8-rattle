// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/metric-recorder.h
// What libv8.so has in another form than src/heap/cppgc_internal/metric_recorder.rs, or alone.

use super::*;

/// Base class used for reporting GC statistics histograms. Embedders interested
/// in collecting histograms should implement the virtual AddMainThreadEvent
/// methods below and pass an instance of the implementation during Heap
/// creation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder {
    pub vptr: *const rt::Table,
}

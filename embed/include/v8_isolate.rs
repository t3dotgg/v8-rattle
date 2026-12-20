// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h
// What libv8.so has in another form than include/v8_isolate.rs, or alone.

use super::*;

impl MemoryPressureLevel {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::None as i32 || number > Self::Critical as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressureLevel {
    None,
    Moderate,
    Critical,
}

impl ContextDependants {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::NoDependants as i32 || number > Self::SomeDependants as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Initial configuration parameters for a new Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateParams {
    /// Allows the host application to provide the address of a function that is
    /// notified each time code is added, moved or removed.
    pub code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
    /// ResourceConstraints to use for the new Isolate.
    pub constraints: ResourceConstraints,
    /// Explicitly specify a startup snapshot blob. The embedder owns the blob.
    /// The embedder *must* ensure that the snapshot is from a trusted source.
    pub snapshot_blob: *const StartupData,
    /// Enables the host application to provide a mechanism for recording
    /// statistics counters.
    pub counter_lookup_callback: Option<unsafe extern "C" fn(*const i8) -> *mut i32>,
    /// Enables the host application to provide a mechanism for recording
    /// histograms. The create_histogram function returns a
    /// histogram which will later be passed to the add_histogram_sample
    /// function.
    pub create_histogram_callback: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_callback: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
    /// The ArrayBuffer::Allocator to use for allocating and freeing the backing
    /// store of ArrayBuffers.
    ///
    /// If the shared_ptr version is used, the Isolate instance and every
    /// |BackingStore| allocated using this allocator hold a std::shared_ptr
    /// to the allocator, in order to facilitate lifetime
    /// management for the allocator instance.
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    /// Specifies an optional nullptr-terminated array of raw addresses in the
    /// embedder that V8 can match against during serialization and use for
    /// deserialization. This array and its content must stay valid for the
    /// entire lifetime of the isolate.
    pub external_references: *const isize,
    /// Whether calling Atomics.wait (a function that may block) is allowed in
    /// this isolate. This can also be configured via set_allow_atomics_wait.
    pub allow_atomics_wait: bool,
    /// Callbacks to invoke in case of fatal or OOM errors.
    pub fatal_error_callback: Option<unsafe extern "C" fn(*const i8, *const i8)>,
    pub oom_error_callback: Option<unsafe extern "C" fn(*const i8, *const OOMDetails)>,
    /// A CppHeap used to construct the Isolate. V8 takes ownership of the
    /// CppHeap passed this way.
    pub cpp_heap: *mut CppHeap,
}

impl OnFailure {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DUMP_ON_FAILURE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl GarbageCollectionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::MinorGarbageCollection as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl IsolatePriority {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::BestEffort as i32 || number > Self::UserBlocking as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl IsolateTimeZoneDetection {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Skip as i32 || number > Self::Redetect as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap.h

use std::ptr;
use crate::include::cppgc::platform::AllocationSampler;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::vector::VectorCustomSpaceBase;
use rt::{Place as _, Ptr, Text as _};

/// A marker that captures the current stack start address.
/// TODO(540324230): Remove once embedders migrate to StackStartScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarker {
    pub stack_start: Ptr<rt::c_void>,
}

impl StackStartMarker {
    #[inline]
    pub unsafe fn new() -> Self { Self { stack_start: Ptr::new(rt::frame_address()) } }

    #[inline]
    pub unsafe fn stack_start(self) -> Ptr<rt::c_void> { self.stack_start }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    pub vptr: Ptr<rt::Table>,
}

/// Specifies whether conservative stack scanning is supported.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackSupport {
    /// Conservative stack scan is supported.
    SupportsConservativeStackScan,
    /// Conservative stack scan is not supported. Embedders may use this option
    /// when using custom infrastructure that is unsupported by the library.
    NoConservativeStackScan,
}

/// Specifies supported marking types.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapMarkingType {
    /// Atomic stop-the-world marking. This option does not require any write
    /// barriers but is the most intrusive in terms of jank.
    Atomic,
    /// Incremental marking interleaves marking with the rest of the application
    /// workload on the same thread.
    Incremental,
    /// Incremental and concurrent marking.
    IncrementalAndConcurrent,
}

/// Specifies supported sweeping types.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapSweepingType {
    /// Atomic stop-the-world sweeping. All of sweeping is performed at once.
    Atomic,
    /// Incremental sweeping interleaves sweeping with the rest of the
    /// application workload on the same thread.
    Incremental,
    /// Incremental and concurrent sweeping. Sweeping is split and interleaved
    /// with the rest of the application.
    IncrementalAndConcurrent,
}

/// Constraints for a Heap setup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapResourceConstraints {
    /// Allows the heap to grow to some initial size in bytes before triggering
    /// garbage collections. This is useful when it is known that applications
    /// need a certain minimum heap to run to avoid repeatedly invoking the
    /// garbage collector when growing the heap.
    pub initial_heap_size_bytes: usize,
}

/// Options specifying Heap properties (e.g. custom spaces) when initializing a
/// heap through `Heap::Create()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapOptions {
    /// Custom spaces added to heap are required to have indices forming a
    /// numbered sequence starting at 0, i.e., their `SPACE_INDEX` must
    /// correspond to the index they reside in the vector.
    pub custom_spaces: VectorCustomSpaceBase,
    /// Specifies whether conservative stack scan is supported. When conservative
    /// stack scan is not supported, the collector may try to invoke
    /// garbage collections using non-nestable task, which are guaranteed to have
    /// no interesting stack, through the provided Platform. If such tasks are
    /// not supported by the Platform, the embedder must take care of invoking
    /// the GC through `force_garbage_collection_slow()`.
    pub stack_support: StackSupport,
    /// Specifies which types of marking are supported by the heap.
    pub marking_support: HeapMarkingType,
    /// Specifies which types of sweeping are supported by the heap.
    pub sweeping_support: HeapSweepingType,
    /// Resource constraints specifying various properties that the internal
    /// GC scheduler follows.
    pub resource_constraints: HeapResourceConstraints,
    /// Optional marker representing the stack start of the thread creating the
    /// heap.
    pub stack_start_marker: optional_3<StackStartMarker>,
    /// Optional allocation sampler.
    pub allocation_sampler: Ptr<AllocationSampler>,
}

impl HeapOptions {
    /// Creates reasonable defaults for instantiating a Heap.
    ///
    /// \returns the HeapOptions that can be passed to `Heap::Create()`.
    #[inline]
    pub unsafe fn default(ret: Ptr<Self>) {
        *ret.m() = Self {
            custom_spaces: VectorCustomSpaceBase::new(),
            stack_support: StackSupport::SupportsConservativeStackScan,
            marking_support: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_support: HeapSweepingType::IncrementalAndConcurrent,
            resource_constraints: HeapResourceConstraints { initial_heap_size_bytes: 0 },
            stack_start_marker: optional_3::from_nullopt_t(NULLOPT),
            allocation_sampler: Ptr::null(),
        };
    }
}

impl rt::Destroy for HeapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapOptions) { HeapOptions::destroy(&*this) }
}

impl HeapResourceConstraints {
    #[inline]
    pub unsafe fn new() -> Self { Self { initial_heap_size_bytes: 0 } }
}

impl HeapOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            custom_spaces: VectorCustomSpaceBase::new(),
            stack_support: StackSupport::SupportsConservativeStackScan,
            marking_support: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_support: HeapSweepingType::IncrementalAndConcurrent,
            resource_constraints: HeapResourceConstraints::new(),
            stack_start_marker: optional_3::from_nullopt_t(NULLOPT),
            allocation_sampler: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            custom_spaces: VectorCustomSpaceBase::new_move(other.custom_spaces.p()),
            stack_support: other.stack_support,
            marking_support: other.marking_support,
            sweeping_support: other.sweeping_support,
            resource_constraints: other.resource_constraints,
            stack_start_marker: other.stack_start_marker,
            allocation_sampler: other.allocation_sampler,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.custom_spaces.destroy_2(); }
}

impl Heap {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVtable {
    pub destroy: unsafe fn(*mut Heap),
    pub delete: unsafe fn(*mut Heap),
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_VTABLE: rt::Const<(rt::VTable<HeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

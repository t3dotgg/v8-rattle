// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap.h

use crate::include::cppgc::platform::AllocationSampler;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;

/// *
/// A marker that captures the current stack start address.
/// TODO(540324230): Remove once embedders migrate to StackStartScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarker {
    pub stack_start_: *mut rt::c_void,
}

impl StackStartMarker {
    #[inline]
    pub unsafe fn new() -> Self { Self { stack_start_: rt::frame_address() } }

    #[inline]
    pub unsafe fn stack_start(self) -> *mut rt::c_void { self.stack_start_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_vtable {
    pub destroy: unsafe fn(*mut Heap),
    pub delete: unsafe fn(*mut Heap),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap {
    pub vptr: *const rt::Table,
}

pub static Heap_VTABLE: rt::Const<(rt::VTable<Heap_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Heap_vtable {
        destroy: Heap::dtor,
        delete: |p0| unsafe {
            Heap::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// *
/// Specifies whether conservative stack scanning is supported.
pub type Heap_StackSupport = u8;
pub mod heap_stack_support {
    /// *
    /// Conservative stack scan is supported.
    pub const kSupportsConservativeStackScan: u8 = 0;
    /// *
    /// Conservative stack scan is not supported. Embedders may use this option
    /// when using custom infrastructure that is unsupported by the library.
    pub const kNoConservativeStackScan: u8 = 1;
}

/// *
/// Specifies supported marking types.
pub type Heap_MarkingType = u8;
pub mod heap_marking_type {
    /// *
    /// Atomic stop-the-world marking. This option does not require any write
    /// barriers but is the most intrusive in terms of jank.
    pub const kAtomic: u8 = 0;
    /// *
    /// Incremental marking interleaves marking with the rest of the application
    /// workload on the same thread.
    pub const kIncremental: u8 = 1;
    /// *
    /// Incremental and concurrent marking.
    pub const kIncrementalAndConcurrent: u8 = 2;
}

/// *
/// Specifies supported sweeping types.
pub type Heap_SweepingType = u8;
pub mod heap_sweeping_type {
    /// *
    /// Atomic stop-the-world sweeping. All of sweeping is performed at once.
    pub const kAtomic: u8 = 0;
    /// *
    /// Incremental sweeping interleaves sweeping with the rest of the
    /// application workload on the same thread.
    pub const kIncremental: u8 = 1;
    /// *
    /// Incremental and concurrent sweeping. Sweeping is split and interleaved
    /// with the rest of the application.
    pub const kIncrementalAndConcurrent: u8 = 2;
}

/// *
/// Constraints for a Heap setup.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_ResourceConstraints {
    /// *
    /// Allows the heap to grow to some initial size in bytes before triggering
    /// garbage collections. This is useful when it is known that applications
    /// need a certain minimum heap to run to avoid repeatedly invoking the
    /// garbage collector when growing the heap.
    pub initial_heap_size_bytes: usize,
}

impl Heap_ResourceConstraints {
    #[inline]
    pub unsafe fn new() -> Self { Self { initial_heap_size_bytes: 0 } }
}

/// *
/// Options specifying Heap properties (e.g. custom spaces) when initializing a
/// heap through `Heap::Create()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Heap_HeapOptions {
    /// *
    /// Custom spaces added to heap are required to have indices forming a
    /// numbered sequence starting at 0, i.e., their `kSpaceIndex` must
    /// correspond to the index they reside in the vector.
    pub custom_spaces: vector_unique_ptr_CustomSpaceBase,
    /// *
    /// Specifies whether conservative stack scan is supported. When conservative
    /// stack scan is not supported, the collector may try to invoke
    /// garbage collections using non-nestable task, which are guaranteed to have
    /// no interesting stack, through the provided Platform. If such tasks are
    /// not supported by the Platform, the embedder must take care of invoking
    /// the GC through `ForceGarbageCollectionSlow()`.
    pub stack_support: Heap_StackSupport,
    /// *
    /// Specifies which types of marking are supported by the heap.
    pub marking_support: Heap_MarkingType,
    /// *
    /// Specifies which types of sweeping are supported by the heap.
    pub sweeping_support: Heap_SweepingType,
    /// *
    /// Resource constraints specifying various properties that the internal
    /// GC scheduler follows.
    pub resource_constraints: Heap_ResourceConstraints,
    /// *
    /// Optional marker representing the stack start of the thread creating the
    /// heap.
    pub stack_start_marker: __Cr_optional_15d95<StackStartMarker>,
    /// *
    /// Optional allocation sampler.
    pub allocation_sampler: *mut AllocationSampler,
}

impl rt::Destroy for Heap_HeapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut Heap_HeapOptions) { Heap_HeapOptions::dtor(this) }
}

impl Heap_HeapOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            custom_spaces: vector_unique_ptr_CustomSpaceBase::new(),
            stack_support: heap_stack_support::kSupportsConservativeStackScan,
            marking_support: heap_marking_type::kIncrementalAndConcurrent,
            sweeping_support: heap_sweeping_type::kIncrementalAndConcurrent,
            resource_constraints: Heap_ResourceConstraints::new(),
            stack_start_marker: __Cr_optional_15d95::<StackStartMarker>::__Cr_new_nullopt_t_7c9c5(nullopt),
            allocation_sampler: std::ptr::null_mut::<AllocationSampler>(),
        }
    }

    #[inline]
    pub unsafe fn new_HeapOptions_ref(p1: *mut Self) -> Self {
        Self {
            custom_spaces: vector_unique_ptr_CustomSpaceBase::__Cr_new_T_8c437(&raw mut (*p1).custom_spaces),
            stack_support: (*p1).stack_support,
            marking_support: (*p1).marking_support,
            sweeping_support: (*p1).sweeping_support,
            resource_constraints: (*p1).resource_constraints,
            stack_start_marker: (*p1).stack_start_marker,
            allocation_sampler: (*p1).allocation_sampler,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_CustomSpaceBase::__Cr_dtor_659fa(&raw mut (*this).custom_spaces);
    }

    /// *
    /// Creates reasonable defaults for instantiating a Heap.
    ///
    /// \returns the HeapOptions that can be passed to `Heap::Create()`.
    #[inline]
    pub unsafe fn Default_(ret: *mut Self) {
        *ret = Self {
            custom_spaces: vector_unique_ptr_CustomSpaceBase::new(),
            stack_support: heap_stack_support::kSupportsConservativeStackScan,
            marking_support: heap_marking_type::kIncrementalAndConcurrent,
            sweeping_support: heap_sweeping_type::kIncrementalAndConcurrent,
            resource_constraints: Heap_ResourceConstraints { initial_heap_size_bytes: 0 },
            stack_start_marker: __Cr_optional_15d95::<StackStartMarker>::__Cr_new_nullopt_t_7c9c5(nullopt),
            allocation_sampler: std::ptr::null_mut::<AllocationSampler>(),
        };
    }
}

impl Heap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Heap_VTABLE.0.0.slots as *const rt::Table } }
}

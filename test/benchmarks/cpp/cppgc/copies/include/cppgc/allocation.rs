// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase, MakeGarbageCollectedTraitInternal,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69,
};
use crate::include::cppgc::internal::gc_info::GCInfoTrait;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TreeNode, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a1fc0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<TreeNode>::internal_Index_9d69e())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMixin, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_cb3a6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<GCedWithMixin>::internal_Index_7ec99(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Holder, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_bfd1f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Holder>::internal_Index_b36cd())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<LargeObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_fff35(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<LargeObject>::internal_Index_c8eff())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TinyObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_31180(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<TinyObject>::internal_Index_ec126())
    }
}

impl MakeGarbageCollectedTraitBase<TreeNode> {
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2e1cc(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TreeNode, 0>::internal_Invoke_AllocationHandle_ref_usize_a1fc0(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_57e84(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithMixin, 1>::internal_Invoke_AllocationHandle_ref_usize_cb3a6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Holder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_93ad9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Holder, 0>::internal_Invoke_AllocationHandle_ref_usize_bfd1f(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LargeObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8970f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<LargeObject, 0>::internal_Invoke_AllocationHandle_ref_usize_fff35(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TinyObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e88cd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TinyObject, 0>::internal_Invoke_AllocationHandle_ref_usize_31180(handle, size)
    }
}

impl MakeGarbageCollectedTrait<TreeNode> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_cdec4(handle: *mut AllocationHandle) -> *mut TreeNode {
        let memory = MakeGarbageCollectedTraitBase::<TreeNode>::cppgc_Allocate_AllocationHandle_ref_usize_2e1cc(
            handle,
            size_of::<TreeNode>(),
        );
        let object = rt::new_at(memory as *mut TreeNode, TreeNode::new());
        MakeGarbageCollectedTraitBase::<TreeNode>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c8101(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixin>::cppgc_Allocate_AllocationHandle_ref_usize_57e84(
            handle,
            size_of::<GCedWithMixin>(),
        );
        let object = rt::new_at(memory as *mut GCedWithMixin, GCedWithMixin::new());
        MakeGarbageCollectedTraitBase::<GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Holder> {
    #[inline]
    pub unsafe fn Call_GCedWithMixin_ptr(handle: *mut AllocationHandle, args: *mut *mut GCedWithMixin) -> *mut Holder {
        let memory = MakeGarbageCollectedTraitBase::<Holder>::cppgc_Allocate_AllocationHandle_ref_usize_93ad9(
            handle,
            size_of::<Holder>(),
        );
        let object = memory as *mut Holder;
        Holder::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<Holder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<LargeObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_49c2f(handle: *mut AllocationHandle) -> *mut LargeObject {
        let memory = MakeGarbageCollectedTraitBase::<LargeObject>::cppgc_Allocate_AllocationHandle_ref_usize_8970f(
            handle,
            size_of::<LargeObject>(),
        );
        let object = rt::new_at(memory as *mut LargeObject, rt::zeroed!(LargeObject));
        MakeGarbageCollectedTraitBase::<LargeObject>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<TinyObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_fcb4f(handle: *mut AllocationHandle) -> *mut TinyObject {
        let memory = MakeGarbageCollectedTraitBase::<TinyObject>::cppgc_Allocate_AllocationHandle_ref_usize_e88cd(
            handle,
            size_of::<TinyObject>(),
        );
        let object = memory as *mut TinyObject;
        MakeGarbageCollectedTraitBase::<TinyObject>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_TreeNode(handle: *mut AllocationHandle) -> *mut TreeNode {
    let object = MakeGarbageCollectedTrait::<TreeNode>::cppgc_Call_AllocationHandle_ref_288_cdec4(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMixin(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<GCedWithMixin>::cppgc_Call_AllocationHandle_ref_288_c8101(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Holder_GCedWithMixin_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
) -> *mut Holder {
    let object = MakeGarbageCollectedTrait::<Holder>::Call_GCedWithMixin_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeObject(handle: *mut AllocationHandle) -> *mut LargeObject {
    let object = MakeGarbageCollectedTrait::<LargeObject>::cppgc_Call_AllocationHandle_ref_288_49c2f(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TinyObject(handle: *mut AllocationHandle) -> *mut TinyObject {
    let object = MakeGarbageCollectedTrait::<TinyObject>::cppgc_Call_AllocationHandle_ref_288_fcb4f(handle);
    object
}

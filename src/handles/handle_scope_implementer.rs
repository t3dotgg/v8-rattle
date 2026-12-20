// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handle-scope-implementer-inl.h, src/handles/handle-scope-implementer.cc, src/handles/handle-scope-implementer.h

use crate::include::v8_internal::{HandleScopeData, KB, kNullAddress};
use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_usize_ptr;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_f1433};
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
use crate::src::utils::memcopy::MemCopy;
use rt::offset_of;

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn SaveContext(this: *mut Self, context: internal_Tagged_c3d49<Context>) {
        DetachableVector::<internal_Tagged_c3d49<Context>>::internal_push_back_T_a034f(
            &raw mut (*this).saved_contexts_,
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn RestoreContext(this: *mut Self) -> internal_Tagged_c3d49<Context> {
        let last_context =
            *DetachableVector::<internal_Tagged_c3d49<Context>>::back(&raw const (*this).saved_contexts_);
        DetachableVectorBase::pop_back(&raw mut (*this).saved_contexts_.base);
        last_context
    }

    #[inline]
    pub unsafe fn LeaveContext(this: *mut Self) {
        DetachableVectorBase::pop_back(&raw mut (*this).entered_contexts_.base);
        Isolate::set_last_entered_context(
            Isolate::FromHandleScopeImplementer(this),
            if DetachableVectorBase::empty(&raw const (*this).entered_contexts_.base) {
                <internal_Tagged_c3d49<NativeContext>>::new()
            } else {
                *DetachableVector::<internal_Tagged_c3d49<NativeContext>>::back(&raw const (*this).entered_contexts_)
            },
        );
    }
}

impl HandleScopeImplementer_EnteredContextRewindScope {
    #[inline]
    pub unsafe fn new(hsi: *mut HandleScopeImplementer) -> Self {
        Self { hsi_: hsi, saved_entered_context_count_: HandleScopeImplementer::EnteredContextCount(hsi) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while (*this).saved_entered_context_count_ < HandleScopeImplementer::EnteredContextCount((*this).hsi_) {
            HandleScopeImplementer::LeaveContext((*this).hsi_);
        }
    }
}

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn LastEnteredContextWas(this: *mut Self, context: internal_Tagged_c3d49<NativeContext>) -> bool {
        !DetachableVectorBase::empty(&raw const (*this).entered_contexts_.base)
            && (*DetachableVector::<internal_Tagged_c3d49<NativeContext>>::back(&raw const (*this).entered_contexts_))
                .base
                .base
                .op_eq::<1>(context.base.base)
    }

    /// If there's a spare block, use it for growing the current scope.
    #[inline]
    pub unsafe fn GetSpareOrNewBlock(this: *mut Self) -> *mut usize {
        let block: *mut usize =
            if !(*this).spare_.is_null() { (*this).spare_ } else { NewArray::<usize>(kHandleBlockSize as usize) };
        (*this).spare_ = std::ptr::null_mut::<usize>();
        block
    }

    #[inline]
    pub unsafe fn DeleteExtensions(this: *mut Self, prev_limit: *mut usize) {
        while !DetachableVectorBase::empty(&raw const (*this).blocks_.base) {
            let block_start = *DetachableVector::<*mut usize>::back(&raw const (*this).blocks_);
            let block_limit = block_start.offset(kHandleBlockSize as isize);
            // SealHandleScope may make the prev_limit to point inside the block.
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if (block_start as usize) < prev_limit as usize && prev_limit as usize <= block_limit as usize {
                break;
            }
            DetachableVectorBase::pop_back(&raw mut (*this).blocks_.base);
            if !(*this).spare_.is_null() {
                internal_DeleteArray_T_63_f1433::<usize>((*this).spare_);
            }
            (*this).spare_ = block_start;
        }
    }

    #[inline]
    pub unsafe fn EnterContext(this: *mut Self, context: internal_Tagged_c3d49<NativeContext>) {
        DetachableVector::<internal_Tagged_c3d49<NativeContext>>::internal_push_back_T_a034f(
            &raw mut (*this).entered_contexts_,
            &raw const context,
        );
        Isolate::set_last_entered_context(Isolate::FromHandleScopeImplementer(this), context);
    }

    /// Returns the last entered context or an empty handle if no
    /// contexts have been entered.
    #[inline]
    pub unsafe fn LastEnteredContext(this: *mut Self) -> DirectHandle<NativeContext> {
        if DetachableVectorBase::empty(&raw const (*this).entered_contexts_.base) {
            return DirectHandle::<NativeContext>::new();
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NativeContext>(
            *DetachableVector::<internal_Tagged_c3d49<NativeContext>>::back(&raw const (*this).entered_contexts_),
            Isolate::FromHandleScopeImplementer(this),
        )
    }

    pub unsafe fn ResetAfterArchive(this: *mut Self) {
        DetachableVectorBase::detach(&raw mut (*this).blocks_.base);
        DetachableVectorBase::detach(&raw mut (*this).entered_contexts_.base);
        DetachableVectorBase::detach(&raw mut (*this).saved_contexts_.base);
        (*this).spare_ = std::ptr::null_mut::<usize>();
        (*this).last_handle_before_persistent_block_ = *HandleScopeImplementer_kInvalidLastHandle.p();
        Isolate::set_last_entered_context(
            Isolate::FromHandleScopeImplementer(this),
            <internal_Tagged_c3d49<NativeContext>>::new(),
        );
    }

    pub unsafe fn Free(this: *mut Self) {
        DetachableVector::<*mut usize>::free(&raw mut (*this).blocks_);
        DetachableVector::<internal_Tagged_c3d49<NativeContext>>::free(&raw mut (*this).entered_contexts_);
        DetachableVector::<internal_Tagged_c3d49<Context>>::free(&raw mut (*this).saved_contexts_);
        if !(*this).spare_.is_null() {
            internal_DeleteArray_T_63_f1433::<usize>((*this).spare_);
            (*this).spare_ = std::ptr::null_mut::<usize>();
        }
    }

    pub unsafe fn BeginPersistentScope(this: *mut Self) {
        (*this).last_handle_before_persistent_block_ =
            (*Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer(this))).next;
    }

    pub unsafe fn FreeThreadResources(this: *mut Self) { Self::Free(this); }

    pub unsafe fn ArchiveThread(this: *mut Self, storage: *mut i8) -> *mut i8 {
        let current = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer(this));
        (*this).handle_scope_data_ = *current;
        MemCopy(storage as *mut rt::c_void, this as *const rt::c_void, size_of::<Self>());
        Self::ResetAfterArchive(this);
        HandleScopeData::Initialize(current);
        storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    /// Threading support for handle data.
    pub unsafe fn ArchiveSpacePerThread() -> i32 { size_of::<Self>() as i32 }

    pub unsafe fn RestoreThread(this: *mut Self, storage: *mut i8) -> *mut i8 {
        MemCopy(this as *mut rt::c_void, storage as *const rt::c_void, size_of::<Self>());
        *Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer(this)) = (*this).handle_scope_data_;
        Isolate::set_last_entered_context(
            Isolate::FromHandleScopeImplementer(this),
            if DetachableVectorBase::empty(&raw const (*this).entered_contexts_.base) {
                <internal_Tagged_c3d49<NativeContext>>::new()
            } else {
                *DetachableVector::<internal_Tagged_c3d49<NativeContext>>::back(&raw const (*this).entered_contexts_)
            },
        );
        storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    pub unsafe fn IterateThis(this: *mut Self, v: *mut RootVisitor) {
        // Iterate over all handles in the blocks except for the last.
        let mut i =
            (DetachableVectorBase::size(Self::blocks(this) as *const DetachableVectorBase) as i32).wrapping_sub(2);
        while i >= 0 {
            let block = *DetachableVector::<*mut usize>::at(Self::blocks(this), i as usize);
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if Self::HasPersistentScope(this)
                && (*this).last_handle_before_persistent_block_ as usize
                    <= block.offset(kHandleBlockSize as isize) as usize
                && (*this).last_handle_before_persistent_block_ as usize >= block as usize
            {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                    v,
                    root::kHandleScope,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(FullObjectSlot::new_usize_ptr(block)),
                    rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).last_handle_before_persistent_block_)),
                );
            } else {
                ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                    v,
                    root::kHandleScope,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(FullObjectSlot::new_usize_ptr(block)),
                    rt::same_bytes(FullObjectSlot::new_usize_ptr(block.offset(kHandleBlockSize as isize))),
                );
            }
            i -= 1;
        }
        // Iterate over live handles in the last block (if any).
        if !DetachableVectorBase::empty(Self::blocks(this) as *const DetachableVectorBase) {
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                v,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(*DetachableVector::<*mut usize>::back(Self::blocks(
                    this,
                )))),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).handle_scope_data_.next)),
            );
        }
        DetachableVector::<internal_Tagged_c3d49<Context>>::internal_shrink_to_fit_d46e5(
            &raw mut (*this).saved_contexts_,
        );
        if !DetachableVectorBase::empty(&raw const (*this).saved_contexts_.base) {
            let start = FullObjectSlot::new_TaggedImpl_1_usize_ptr(
                DetachableVector::<internal_Tagged_c3d49<Context>>::front(&raw const (*this).saved_contexts_)
                    as *mut TaggedImpl<1, usize>,
            );
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                v,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(start),
                rt::same_bytes(start.base.internal_op_add_u32_const_8235e(DetachableVectorBase::size(
                    &raw const (*this).saved_contexts_.base,
                ) as u32)),
            );
        }
        DetachableVector::<internal_Tagged_c3d49<NativeContext>>::internal_shrink_to_fit_d46e5(
            &raw mut (*this).entered_contexts_,
        );
        if !DetachableVectorBase::empty(&raw const (*this).entered_contexts_.base) {
            let start = FullObjectSlot::new_TaggedImpl_1_usize_ptr(DetachableVector::<
                internal_Tagged_c3d49<NativeContext>,
            >::front(
                &raw const (*this).entered_contexts_
            ) as *mut TaggedImpl<1, usize>);
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
                v,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(start),
                rt::same_bytes(start.base.internal_op_add_u32_const_8235e(DetachableVectorBase::size(
                    &raw const (*this).entered_contexts_.base,
                ) as u32)),
            );
        }
    }

    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor) {
        let current = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer(this));
        (*this).handle_scope_data_ = *current;
        Self::IterateThis(this, v);
    }

    pub unsafe fn Iterate_i8_ptr(v: *mut RootVisitor, storage: *mut i8) -> *mut i8 {
        let scope_implementer = storage as *mut Self;
        Self::IterateThis(scope_implementer, v);
        storage.offset(Self::ArchiveSpacePerThread() as isize)
    }

    pub unsafe fn DetachPersistent(this: *mut Self, first_block: *mut usize) -> unique_ptr_PersistentHandles {
        let p_1 = rt::operator_new(size_of::<PersistentHandles>()) as *mut PersistentHandles;
        PersistentHandles::ctor(p_1, Isolate::FromHandleScopeImplementer(this));
        let mut ph = unique_ptr_PersistentHandles::new_165(p_1);
        let _ph = rt::guard(&raw mut ph);
        let mut block_start = std::ptr::null_mut::<usize>();
        loop {
            block_start = *DetachableVector::<*mut usize>::back(&raw const (*this).blocks_);
            vector_usize_ptr::__Cr_push_back_T_7444b(
                &raw mut (*ph.op_arrow()).blocks_,
                *DetachableVector::<*mut usize>::back(&raw const (*this).blocks_),
            );
            DetachableVectorBase::pop_back(&raw mut (*this).blocks_.base);
            if block_start == first_block {
                break;
            }
        }
        // ph->blocks_ now contains the blocks installed on the HandleScope stack
        // since BeginPersistentScope was called, but in reverse order.

        // Switch first and last blocks, such that the last block is the one
        // that is potentially half full.
        __Cr_swap_T_T_41_4e003::<*mut usize>(
            vector_usize_ptr::front(&raw mut (*ph.op_arrow()).blocks_),
            vector_usize_ptr::back(&raw mut (*ph.op_arrow()).blocks_),
        );
        (*ph.op_arrow()).block_next_ = (*Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer(this))).next;
        block_start = *vector_usize_ptr::back(&raw mut (*ph.op_arrow()).blocks_);
        (*ph.op_arrow()).block_limit_ = block_start.offset(kHandleBlockSize as isize);
        (*this).last_handle_before_persistent_block_ = *HandleScopeImplementer_kInvalidLastHandle.p();
        core::mem::forget(_ph);
        ph
    }
}

/// This class is here in order to be able to declare it a friend of
/// HandleScope.  Moving these methods to be members of HandleScope would be
/// neat in some ways, but it would expose internal implementation details in
/// our public header file, which is undesirable.
///
/// An isolate has a single instance of this class to hold the current thread's
/// data. In multithreaded V8 programs this data is copied in and out of storage
/// so that the currently executing thread always has its own copy of this
/// data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScopeImplementer {
    pub blocks_: DetachableVector<*mut usize>,
    /// Used as a stack to keep track of entered contexts.
    pub entered_contexts_: DetachableVector<internal_Tagged_c3d49<NativeContext>>,
    /// Used as a stack to keep track of saved contexts.
    pub saved_contexts_: DetachableVector<internal_Tagged_c3d49<Context>>,
    pub spare_: *mut usize,
    pub last_handle_before_persistent_block_: *mut usize,
    /// This is only used for threading support.
    pub handle_scope_data_: HandleScopeData,
}

impl HandleScopeImplementer {
    pub const kSizeInBytes: i32 = (11 * kSystemPointerSize).wrapping_add(HandleScopeData::kSizeInBytes as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScopeImplementer_EnteredContextRewindScope {
    pub hsi_: *mut HandleScopeImplementer,
    pub saved_entered_context_count_: usize,
}

impl rt::Destroy for HandleScopeImplementer_EnteredContextRewindScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleScopeImplementer_EnteredContextRewindScope) {
        HandleScopeImplementer_EnteredContextRewindScope::dtor(this)
    }
}

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            blocks_: DetachableVector::<*mut usize>::new(),
            entered_contexts_: DetachableVector::<internal_Tagged_c3d49<NativeContext>>::new(),
            saved_contexts_: DetachableVector::<internal_Tagged_c3d49<Context>>::new(),
            spare_: std::ptr::null_mut::<usize>(),
            last_handle_before_persistent_block_: *HandleScopeImplementer_kInvalidLastHandle.p(),
            handle_scope_data_: rt::room!(HandleScopeData),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_DeleteArray_T_63_f1433::<usize>((*this).spare_);
        DetachableVector::<internal_Tagged_c3d49<Context>>::dtor(&raw mut (*this).saved_contexts_);
        DetachableVector::<internal_Tagged_c3d49<NativeContext>>::dtor(&raw mut (*this).entered_contexts_);
        DetachableVector::<*mut usize>::dtor(&raw mut (*this).blocks_);
    }

    #[inline]
    pub unsafe fn EnteredContextCount(this: *const Self) -> usize {
        DetachableVectorBase::size(&raw const (*this).entered_contexts_.base)
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> *mut DetachableVector<*mut usize> { &raw mut (*this).blocks_ }

    pub const kSentinel: usize = kNullAddress;
}

pub static HandleScopeImplementer_kSentinel_: rt::Const<usize> = rt::Const::new(HandleScopeImplementer::kSentinel);

pub static HandleScopeImplementer_kInvalidLastHandle: rt::Const<*mut usize> =
    rt::Const::new(HandleScopeImplementer_kSentinel_.p() as *mut usize);

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn HasPersistentScope(this: *const Self) -> bool {
        (*this).last_handle_before_persistent_block_ != *HandleScopeImplementer_kInvalidLastHandle.p()
    }

    pub const kEnteredContextsOffset: usize = offset_of!(Self, entered_contexts_);
}

const _: () = assert!(HandleScopeImplementer::kSizeInBytes as usize == size_of::<HandleScopeImplementer>());

/// fit in one page
pub const kHandleBlockSize: i32 = KB - 2;

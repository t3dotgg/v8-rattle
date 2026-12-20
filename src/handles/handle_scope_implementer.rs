// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handle-scope-implementer-inl.h, src/handles/handle-scope-implementer.cc, src/handles/handle-scope-implementer.h

use crate::include::v8_internal::{HandleScopeData, KB, NULL_ADDRESS};
use crate::lib::memory::UniquePtrPersistentHandles;
use crate::lib::utility::swap_ref;
use crate::lib::vector::VectorUsizePtrAllocator;
use crate::src::common::globals::{HeapObjectReferenceType, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::detachable_vector::{DetachableVector, DetachableVectorBase};
use crate::src::utils::memcopy::mem_copy;
use rt::offset_of;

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
    pub blocks: DetachableVector<*mut usize>,
    /// Used as a stack to keep track of entered contexts.
    pub entered_contexts: DetachableVector<Tagged<NativeContext>>,
    /// Used as a stack to keep track of saved contexts.
    pub saved_contexts: DetachableVector<Tagged<Context>>,
    pub spare: *mut usize,
    pub last_handle_before_persistent_block: *mut usize,
    /// This is only used for threading support.
    pub handle_scope_data: HandleScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnteredContextRewindScope {
    pub hsi: *mut HandleScopeImplementer,
    pub saved_entered_context_count: usize,
}

impl rt::Destroy for EnteredContextRewindScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnteredContextRewindScope) { EnteredContextRewindScope::destroy(this) }
}

impl HandleScopeImplementer {
    pub const SIZE_IN_BYTES: i32 = (11 * SYSTEM_POINTER_SIZE).wrapping_add(HandleScopeData::SIZE_IN_BYTES as i32);

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            blocks: DetachableVector::<*mut usize>::new(),
            entered_contexts: DetachableVector::<Tagged<NativeContext>>::new(),
            saved_contexts: DetachableVector::<Tagged<Context>>::new(),
            spare: std::ptr::null_mut::<usize>(),
            last_handle_before_persistent_block: *INVALID_LAST_HANDLE.p(),
            handle_scope_data: rt::room!(HandleScopeData),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        delete_array::<usize>((*this).spare);
        DetachableVector::<Tagged<Context>>::destroy(&raw mut (*this).saved_contexts);
        DetachableVector::<Tagged<NativeContext>>::destroy(&raw mut (*this).entered_contexts);
        DetachableVector::<*mut usize>::destroy(&raw mut (*this).blocks);
    }

    #[inline]
    pub unsafe fn entered_context_count(this: *const Self) -> usize {
        DetachableVectorBase::size(&raw const (*this).entered_contexts.base)
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> *mut DetachableVector<*mut usize> { &raw mut (*this).blocks }

    pub const SENTINEL: usize = NULL_ADDRESS;
}

pub static SENTINEL_STATIC: rt::Const<usize> = rt::Const::new(HandleScopeImplementer::SENTINEL);

pub static INVALID_LAST_HANDLE: rt::Const<*mut usize> = rt::Const::new(SENTINEL_STATIC.p() as *mut usize);

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn has_persistent_scope(this: *const Self) -> bool {
        (*this).last_handle_before_persistent_block != *INVALID_LAST_HANDLE.p()
    }

    pub const ENTERED_CONTEXTS_OFFSET: usize = offset_of!(Self, entered_contexts);
}

const _: () = assert!(HandleScopeImplementer::SIZE_IN_BYTES as usize == size_of::<HandleScopeImplementer>());

/// fit in one page
pub const HANDLE_BLOCK_SIZE: i32 = KB - 2;

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn save_context(this: *mut Self, context: Tagged<Context>) {
        DetachableVector::<Tagged<Context>>::push_back(&raw mut (*this).saved_contexts, &raw const context);
    }

    #[inline]
    pub unsafe fn restore_context(this: *mut Self) -> Tagged<Context> {
        let last_context = *DetachableVector::<Tagged<Context>>::back(&raw const (*this).saved_contexts);
        DetachableVectorBase::pop_back(&raw mut (*this).saved_contexts.base);
        last_context
    }

    #[inline]
    pub unsafe fn leave_context(this: *mut Self) {
        DetachableVectorBase::pop_back(&raw mut (*this).entered_contexts.base);
        Isolate::set_last_entered_context(
            Isolate::from_handle_scope_implementer(this),
            if DetachableVectorBase::empty(&raw const (*this).entered_contexts.base) {
                <Tagged<NativeContext>>::new()
            } else {
                *DetachableVector::<Tagged<NativeContext>>::back(&raw const (*this).entered_contexts)
            },
        );
    }
}

impl EnteredContextRewindScope {
    #[inline]
    pub unsafe fn new(hsi: *mut HandleScopeImplementer) -> Self {
        Self { hsi, saved_entered_context_count: HandleScopeImplementer::entered_context_count(hsi) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        while (*this).saved_entered_context_count < HandleScopeImplementer::entered_context_count((*this).hsi) {
            HandleScopeImplementer::leave_context((*this).hsi);
        }
    }
}

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn last_entered_context_was(this: *mut Self, context: Tagged<NativeContext>) -> bool {
        !DetachableVectorBase::empty(&raw const (*this).entered_contexts.base)
            && (*DetachableVector::<Tagged<NativeContext>>::back(&raw const (*this).entered_contexts))
                .base
                .base
                .eq(context.base.base)
    }

    /// If there's a spare block, use it for growing the current scope.
    #[inline]
    pub unsafe fn get_spare_or_new_block(this: *mut Self) -> *mut usize {
        let block: *mut usize =
            if !(*this).spare.is_null() { (*this).spare } else { new_array::<usize>(HANDLE_BLOCK_SIZE as usize) };
        (*this).spare = std::ptr::null_mut::<usize>();
        block
    }

    #[inline]
    pub unsafe fn delete_extensions(this: *mut Self, prev_limit: *mut usize) {
        while !DetachableVectorBase::empty(&raw const (*this).blocks.base) {
            let block_start = *DetachableVector::<*mut usize>::back(&raw const (*this).blocks);
            let block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            // SealHandleScope may make the prev_limit to point inside the block.
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if (block_start as usize) < prev_limit as usize && prev_limit as usize <= block_limit as usize {
                break;
            }
            DetachableVectorBase::pop_back(&raw mut (*this).blocks.base);
            if !(*this).spare.is_null() {
                delete_array::<usize>((*this).spare);
            }
            (*this).spare = block_start;
        }
    }

    #[inline]
    pub unsafe fn enter_context(this: *mut Self, context: Tagged<NativeContext>) {
        DetachableVector::<Tagged<NativeContext>>::push_back(&raw mut (*this).entered_contexts, &raw const context);
        Isolate::set_last_entered_context(Isolate::from_handle_scope_implementer(this), context);
    }

    /// Returns the last entered context or an empty handle if no
    /// contexts have been entered.
    #[inline]
    pub unsafe fn last_entered_context(this: *mut Self) -> DirectHandle<NativeContext> {
        if DetachableVectorBase::empty(&raw const (*this).entered_contexts.base) {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(
            *DetachableVector::<Tagged<NativeContext>>::back(&raw const (*this).entered_contexts),
            Isolate::from_handle_scope_implementer(this),
        )
    }

    pub unsafe fn reset_after_archive(this: *mut Self) {
        DetachableVectorBase::detach(&raw mut (*this).blocks.base);
        DetachableVectorBase::detach(&raw mut (*this).entered_contexts.base);
        DetachableVectorBase::detach(&raw mut (*this).saved_contexts.base);
        (*this).spare = std::ptr::null_mut::<usize>();
        (*this).last_handle_before_persistent_block = *INVALID_LAST_HANDLE.p();
        Isolate::set_last_entered_context(Isolate::from_handle_scope_implementer(this), <Tagged<NativeContext>>::new());
    }

    pub unsafe fn free(this: *mut Self) {
        DetachableVector::<*mut usize>::free(&raw mut (*this).blocks);
        DetachableVector::<Tagged<NativeContext>>::free(&raw mut (*this).entered_contexts);
        DetachableVector::<Tagged<Context>>::free(&raw mut (*this).saved_contexts);
        if !(*this).spare.is_null() {
            delete_array::<usize>((*this).spare);
            (*this).spare = std::ptr::null_mut::<usize>();
        }
    }

    pub unsafe fn begin_persistent_scope(this: *mut Self) {
        (*this).last_handle_before_persistent_block =
            (*Isolate::handle_scope_data(Isolate::from_handle_scope_implementer(this))).next;
    }

    pub unsafe fn free_thread_resources(this: *mut Self) { Self::free(this); }

    pub unsafe fn archive_thread(this: *mut Self, storage: *mut i8) -> *mut i8 {
        let current = Isolate::handle_scope_data(Isolate::from_handle_scope_implementer(this));
        (*this).handle_scope_data = *current;
        mem_copy(storage as *mut rt::c_void, this as *const rt::c_void, size_of::<Self>());
        Self::reset_after_archive(this);
        HandleScopeData::initialize(current);
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    /// Threading support for handle data.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<Self>() as i32 }

    pub unsafe fn restore_thread(this: *mut Self, storage: *mut i8) -> *mut i8 {
        mem_copy(this as *mut rt::c_void, storage as *const rt::c_void, size_of::<Self>());
        *Isolate::handle_scope_data(Isolate::from_handle_scope_implementer(this)) = (*this).handle_scope_data;
        Isolate::set_last_entered_context(
            Isolate::from_handle_scope_implementer(this),
            if DetachableVectorBase::empty(&raw const (*this).entered_contexts.base) {
                <Tagged<NativeContext>>::new()
            } else {
                *DetachableVector::<Tagged<NativeContext>>::back(&raw const (*this).entered_contexts)
            },
        );
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_this(this: *mut Self, v: *mut RootVisitor) {
        // Iterate over all handles in the blocks except for the last.
        let mut i =
            (DetachableVectorBase::size(Self::blocks(this) as *const DetachableVectorBase) as i32).wrapping_sub(2);
        while i >= 0 {
            let block = *DetachableVector::<*mut usize>::at(Self::blocks(this), i as usize);
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if Self::has_persistent_scope(this)
                && (*this).last_handle_before_persistent_block as usize
                    <= block.offset(HANDLE_BLOCK_SIZE as isize) as usize
                && (*this).last_handle_before_persistent_block as usize >= block as usize
            {
                ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                    v,
                    Root::HandleScope as i32,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(FullObjectSlot::with_ptr_ptr(block)),
                    rt::same_bytes(FullObjectSlot::with_ptr_ptr((*this).last_handle_before_persistent_block)),
                );
            } else {
                ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                    v,
                    Root::HandleScope as i32,
                    std::ptr::null::<i8>(),
                    rt::same_bytes(FullObjectSlot::with_ptr_ptr(block)),
                    rt::same_bytes(FullObjectSlot::with_ptr_ptr(block.offset(HANDLE_BLOCK_SIZE as isize))),
                );
            }
            i -= 1;
        }
        // Iterate over live handles in the last block (if any).
        if !DetachableVectorBase::empty(Self::blocks(this) as *const DetachableVectorBase) {
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                v,
                Root::HandleScope as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr(*DetachableVector::<*mut usize>::back(Self::blocks(this)))),
                rt::same_bytes(FullObjectSlot::with_ptr_ptr((*this).handle_scope_data.next)),
            );
        }
        DetachableVector::<Tagged<Context>>::shrink_to_fit(&raw mut (*this).saved_contexts);
        if !DetachableVectorBase::empty(&raw const (*this).saved_contexts.base) {
            let start = FullObjectSlot::with_object(DetachableVector::<Tagged<Context>>::front(
                &raw const (*this).saved_contexts,
            )
                as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>);
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                v,
                Root::HandleScope as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(start),
                rt::same_bytes(
                    start.base.add_u32(DetachableVectorBase::size(&raw const (*this).saved_contexts.base) as u32),
                ),
            );
        }
        DetachableVector::<Tagged<NativeContext>>::shrink_to_fit(&raw mut (*this).entered_contexts);
        if !DetachableVectorBase::empty(&raw const (*this).entered_contexts.base) {
            let start = FullObjectSlot::with_object(DetachableVector::<Tagged<NativeContext>>::front(
                &raw const (*this).entered_contexts,
            )
                as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>);
            ((**(v as *const *const RootVisitorVtable)).visit_root_pointers)(
                v,
                Root::HandleScope as i32,
                std::ptr::null::<i8>(),
                rt::same_bytes(start),
                rt::same_bytes(
                    start.base.add_u32(DetachableVectorBase::size(&raw const (*this).entered_contexts.base) as u32),
                ),
            );
        }
    }

    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        let current = Isolate::handle_scope_data(Isolate::from_handle_scope_implementer(this));
        (*this).handle_scope_data = *current;
        Self::iterate_this(this, v);
    }

    pub unsafe fn iterate_with_storage(v: *mut RootVisitor, storage: *mut i8) -> *mut i8 {
        let scope_implementer = storage as *mut Self;
        Self::iterate_this(scope_implementer, v);
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn detach_persistent(this: *mut Self, first_block: *mut usize) -> UniquePtrPersistentHandles {
        let p = rt::operator_new(size_of::<PersistentHandles>()) as *mut PersistentHandles;
        PersistentHandles::construct(p, Isolate::from_handle_scope_implementer(this));
        let mut ph = UniquePtrPersistentHandles::with_p(p);
        let _ph = rt::guard(&raw mut ph);
        let mut block_start = std::ptr::null_mut::<usize>();
        loop {
            block_start = *DetachableVector::<*mut usize>::back(&raw const (*this).blocks);
            VectorUsizePtrAllocator::push_back(
                &raw mut (*ph.arrow()).blocks,
                *DetachableVector::<*mut usize>::back(&raw const (*this).blocks),
            );
            DetachableVectorBase::pop_back(&raw mut (*this).blocks.base);
            if block_start == first_block {
                break;
            }
        }
        // ph->blocks now contains the blocks installed on the HandleScope stack
        // since begin_persistent_scope was called, but in reverse order.

        // Switch first and last blocks, such that the last block is the one
        // that is potentially half full.
        swap_ref::<*mut usize>(
            VectorUsizePtrAllocator::front(&raw mut (*ph.arrow()).blocks),
            VectorUsizePtrAllocator::back(&raw mut (*ph.arrow()).blocks),
        );
        (*ph.arrow()).block_next = (*Isolate::handle_scope_data(Isolate::from_handle_scope_implementer(this))).next;
        block_start = *VectorUsizePtrAllocator::back(&raw mut (*ph.arrow()).blocks);
        (*ph.arrow()).block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
        (*this).last_handle_before_persistent_block = *INVALID_LAST_HANDLE.p();
        core::mem::forget(_ph);
        ph
    }
}

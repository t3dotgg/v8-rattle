// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handle-scope-implementer-inl.h, src/handles/handle-scope-implementer.cc, src/handles/handle-scope-implementer.h

use crate::include::v8_internal::{HandleScopeData, KB, NULL_ADDRESS};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::utility::swap_mut;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::detachable_vector::DetachableVector;
use crate::src::utils::memcopy::mem_copy;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::utils::detachable_vector::DetachableVectorBase};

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
    pub blocks: DetachableVector<Ptr<usize>>,
    /// Used as a stack to keep track of entered contexts.
    pub entered_contexts: DetachableVector<Tagged<NativeContext>>,
    /// Used as a stack to keep track of saved contexts.
    pub saved_contexts: DetachableVector<Tagged<Context>>,
    pub spare: Ptr<usize>,
    pub last_handle_before_persistent_block: Ptr<usize>,
    /// This is only used for threading support.
    pub handle_scope_data: HandleScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnteredContextRewindScope {
    pub hsi: Ptr<HandleScopeImplementer>,
    pub saved_entered_context_count: usize,
}

impl rt::Destroy for EnteredContextRewindScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnteredContextRewindScope) { EnteredContextRewindScope::destroy(&*this) }
}

impl HandleScopeImplementer {
    pub const SIZE_IN_BYTES: i32 = (11 * SYSTEM_POINTER_SIZE).wrapping_add(HandleScopeData::SIZE_IN_BYTES as i32);

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            blocks: DetachableVector::new(),
            entered_contexts: DetachableVector::new(),
            saved_contexts: DetachableVector::new(),
            spare: Ptr::null(),
            last_handle_before_persistent_block: *INVALID_LAST_HANDLE.p(),
            handle_scope_data: rt::room!(HandleScopeData),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        delete_array(self.spare);
        self.saved_contexts.destroy();
        self.entered_contexts.destroy();
        self.blocks.destroy();
    }

    #[inline]
    pub unsafe fn entered_context_count(&self) -> usize { self.entered_contexts.size() }

    #[inline]
    pub unsafe fn blocks(&self) -> Ptr<DetachableVector<Ptr<usize>>> { self.blocks.p() }

    pub const SENTINEL: usize = NULL_ADDRESS;
}

pub static SENTINEL_STATIC: rt::Const<usize> = rt::Const::new(HandleScopeImplementer::SENTINEL);

pub static INVALID_LAST_HANDLE: rt::Const<Ptr<usize>> = rt::Const::new(SENTINEL_STATIC.p());

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn has_persistent_scope(&self) -> bool {
        self.last_handle_before_persistent_block != *INVALID_LAST_HANDLE.p()
    }

    pub const ENTERED_CONTEXTS_OFFSET: usize = offset_of!(Self, entered_contexts);
}

const _: () = assert!(HandleScopeImplementer::SIZE_IN_BYTES as usize == size_of::<HandleScopeImplementer>());

/// fit in one page
pub const HANDLE_BLOCK_SIZE: i32 = KB - 2;

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn save_context(&self, context: Tagged<Context>) { self.saved_contexts.push_back(context.p()); }

    #[inline]
    pub unsafe fn restore_context(&self) -> Tagged<Context> {
        let last_context = *self.saved_contexts.back();
        self.saved_contexts.pop_back();
        last_context
    }

    #[inline]
    pub unsafe fn leave_context(&self) {
        rt::dcheck!(!DetachableVectorBase::empty(&self.entered_contexts));
        self.entered_contexts.pop_back();
        Isolate::from_handle_scope_implementer(self.p()).set_last_entered_context(if self.entered_contexts.empty() {
            <Tagged<NativeContext>>::new()
        } else {
            *self.entered_contexts.back()
        });
    }
}

impl EnteredContextRewindScope {
    #[inline]
    pub unsafe fn new(hsi: Ptr<HandleScopeImplementer>) -> Self {
        Self { hsi, saved_entered_context_count: hsi.entered_context_count() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.saved_entered_context_count <= self.hsi.entered_context_count());
        while self.saved_entered_context_count < self.hsi.entered_context_count() {
            self.hsi.leave_context();
        }
    }
}

impl HandleScopeImplementer {
    #[inline]
    pub unsafe fn last_entered_context_was(&self, context: Tagged<NativeContext>) -> bool {
        !self.entered_contexts.empty() && self.entered_contexts.back().base.base.eq(context.base.base)
    }

    /// If there's a spare block, use it for growing the current scope.
    #[inline]
    pub unsafe fn get_spare_or_new_block(&self) -> Ptr<usize> {
        let block: Ptr<usize> =
            if !self.spare.is_null() { self.spare } else { new_array::<usize>(HANDLE_BLOCK_SIZE as usize) };
        self.m().spare = Ptr::null();
        block
    }

    #[inline]
    pub unsafe fn delete_extensions(&self, prev_limit: Ptr<usize>) {
        while !self.blocks.empty() {
            let block_start = *self.blocks.back();
            let block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
            // SealHandleScope may make the prev_limit to point inside the block.
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if (block_start.raw() as usize) < prev_limit.raw() as usize
                && prev_limit.raw() as usize <= block_limit.raw() as usize
            {
                break;
            }
            self.blocks.pop_back();
            if !self.spare.is_null() {
                delete_array(self.spare);
            }
            self.m().spare = block_start;
        }
        rt::dcheck!(
            (DetachableVectorBase::empty(&self.blocks) && prev_limit.is_null())
                || (!DetachableVectorBase::empty(&self.blocks) && !prev_limit.is_null())
        );
    }

    #[inline]
    pub unsafe fn enter_context(&self, context: Tagged<NativeContext>) {
        self.entered_contexts.push_back(context.p());
        Isolate::from_handle_scope_implementer(self.p()).set_last_entered_context(context);
    }

    /// Returns the last entered context or an empty handle if no
    /// contexts have been entered.
    #[inline]
    pub unsafe fn last_entered_context(&self) -> DirectHandle<NativeContext> {
        if self.entered_contexts.empty() {
            return DirectHandle::new();
        }
        direct_handle_tagged(*self.entered_contexts.back(), Isolate::from_handle_scope_implementer(self.p()))
    }

    pub unsafe fn reset_after_archive(&self) {
        self.blocks.detach();
        self.entered_contexts.detach();
        self.saved_contexts.detach();
        self.m().spare = Ptr::null();
        self.m().last_handle_before_persistent_block = *INVALID_LAST_HANDLE.p();
        Isolate::from_handle_scope_implementer(self.p()).set_last_entered_context(Tagged::new());
    }

    pub unsafe fn free(&self) {
        rt::dcheck!(DetachableVectorBase::empty(&self.blocks));
        rt::dcheck!(DetachableVectorBase::empty(&self.entered_contexts));
        rt::dcheck!(DetachableVectorBase::empty(&self.saved_contexts));
        self.blocks.free();
        self.entered_contexts.free();
        self.saved_contexts.free();
        if !self.spare.is_null() {
            delete_array(self.spare);
            self.m().spare = Ptr::null();
        }
        rt::dcheck!(Isolate::from_handle_scope_implementer(self.p()).thread_local_top_mut().call_depth_is_zero());
    }

    pub unsafe fn begin_persistent_scope(&self) {
        rt::dcheck!(self.last_handle_before_persistent_block == *INVALID_LAST_HANDLE.p());
        self.m().last_handle_before_persistent_block =
            Isolate::from_handle_scope_implementer(self.p()).handle_scope_data().next;
    }

    pub unsafe fn free_thread_resources(&self) { self.free(); }

    pub unsafe fn archive_thread(&self, storage: Ptr<i8>) -> Ptr<i8> {
        let current = Isolate::from_handle_scope_implementer(self.p()).handle_scope_data();
        self.m().handle_scope_data = *current;
        mem_copy(storage.cast(), self.p().cast(), size_of::<Self>());
        self.reset_after_archive();
        current.initialize();
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    /// Threading support for handle data.
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<Self>() as i32 }

    pub unsafe fn restore_thread(&self, storage: Ptr<i8>) -> Ptr<i8> {
        mem_copy(self.p().cast(), storage.cast(), size_of::<Self>());
        *Isolate::from_handle_scope_implementer(self.p()).handle_scope_data().m() = self.handle_scope_data;
        Isolate::from_handle_scope_implementer(self.p()).set_last_entered_context(if self.entered_contexts.empty() {
            <Tagged<NativeContext>>::new()
        } else {
            *self.entered_contexts.back()
        });
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_this(&self, v: Ptr<RootVisitor>) {
        // Iterate over all handles in the blocks except for the last.
        let mut i = (self.blocks().size() as i32).wrapping_sub(2);
        while i >= 0 {
            let block = *self.blocks().at(i as usize);
            // Cast possibly-unrelated pointers to plain Address before comparing them
            // to avoid undefined behavior.
            if self.has_persistent_scope()
                && self.last_handle_before_persistent_block.raw() as usize
                    <= block.offset(HANDLE_BLOCK_SIZE as isize).raw() as usize
                && self.last_handle_before_persistent_block.raw() as usize >= block.raw() as usize
            {
                v.visit_root_pointers(
                    Root::HandleScope,
                    Ptr::null(),
                    FullObjectSlot::with_ptr_ptr(block),
                    FullObjectSlot::with_ptr_ptr(self.last_handle_before_persistent_block),
                );
            // DCHECK(!found_block_before_persistent);
            } else {
                v.visit_root_pointers(
                    Root::HandleScope,
                    Ptr::null(),
                    FullObjectSlot::with_ptr_ptr(block),
                    FullObjectSlot::with_ptr_ptr(block.offset(HANDLE_BLOCK_SIZE as isize)),
                );
            }
            i -= 1;
        }
        // DCHECK_EQ(has_persistent_scope() && last_handle_before_persistent_block != nullptr,
        //     found_block_before_persistent);
        // Iterate over live handles in the last block (if any).
        if !self.blocks().empty() {
            v.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                FullObjectSlot::with_ptr_ptr(*self.blocks().back()),
                FullObjectSlot::with_ptr_ptr(self.handle_scope_data.next),
            );
        }
        self.saved_contexts.shrink_to_fit();
        if !self.saved_contexts.empty() {
            let start = FullObjectSlot::with_object(self.saved_contexts.front().cast());
            v.visit_root_pointers(Root::HandleScope, Ptr::null(), start, start.add(self.saved_contexts.size() as u32));
        }
        self.entered_contexts.shrink_to_fit();
        if !self.entered_contexts.empty() {
            let start = FullObjectSlot::with_object(self.entered_contexts.front().cast());
            v.visit_root_pointers(
                Root::HandleScope,
                Ptr::null(),
                start,
                start.add(self.entered_contexts.size() as u32),
            );
        }
    }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        let current = Isolate::from_handle_scope_implementer(self.p()).handle_scope_data();
        self.m().handle_scope_data = *current;
        self.iterate_this(v);
    }

    pub unsafe fn iterate_with_storage(v: Ptr<RootVisitor>, storage: Ptr<i8>) -> Ptr<i8> {
        let scope_implementer = storage.cast::<Self>();
        scope_implementer.iterate_this(v);
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn detach_persistent(
        &self,
        first_block: Ptr<usize>,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        let p = rt::operator_new(size_of::<PersistentHandles>()).cast::<PersistentHandles>();
        p.construct(Isolate::from_handle_scope_implementer(self.p()));
        let mut ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::with_ptr(p);
        let _ph = rt::guard(ph.p());
        rt::dcheck!(self.has_persistent_scope());
        rt::dcheck!(!first_block.is_null());
        let mut block_start = Ptr::<usize>::null();
        loop {
            block_start = *self.blocks.back();
            ph.blocks.push_back_copy(*self.blocks.back());
            self.blocks.pop_back();
            if block_start == first_block {
                break;
            }
        }
        // ph->blocks now contains the blocks installed on the HandleScope stack
        // since begin_persistent_scope was called, but in reverse order.

        // Switch first and last blocks, such that the last block is the one
        // that is potentially half full.
        // DCHECK(!ph->blocks.empty());
        swap_mut(ph.blocks.front_mut(), ph.blocks.back_mut());
        ph.m().block_next = Isolate::from_handle_scope_implementer(self.p()).handle_scope_data().next;
        block_start = *ph.blocks.back_mut();
        ph.m().block_limit = block_start.offset(HANDLE_BLOCK_SIZE as isize);
        rt::dcheck!(DetachableVectorBase::empty(&self.blocks) == self.last_handle_before_persistent_block.is_null());
        self.m().last_handle_before_persistent_block = *INVALID_LAST_HANDLE.p();
        core::mem::forget(_ph);
        ph
    }
}

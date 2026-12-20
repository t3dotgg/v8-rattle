// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-promise-inl.h, src/objects/js-promise.h

use crate::include::v8_promise::PromiseState;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BitFieldBool2U32, BitFieldBool3U32,
    BitFieldBool4U32, BitFieldPromiseState, BitFieldU32_5,
};
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::JSObjectWithEmbedderSlots;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::UnionPromiseReaction;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromise {
    pub base: JSObjectWithEmbedderSlots,
    /// Smi 0 terminated list of PromiseReaction objects in case the JSPromise
    /// was not settled yet, otherwise the result.
    pub reactions_or_result: TaggedMember<UnionPromiseReaction>,
    pub flags: SmiBitFieldMember<JSPromiseFlags>,
}
const _: () = assert!(PromiseState::Pending as i32 == 0);
const _: () = assert!(PromiseState::Fulfilled as i32 == 1);
const _: () = assert!(PromiseState::Rejected as i32 == 2);

/// Flags layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseFlags {
    pub base: BitFieldGroup<JSPromiseFlags, u32>,
}

impl JSPromiseFlags {
    #[inline]
    pub unsafe fn status(self) -> PromiseState { self.base.get::<PromiseState, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_status(self, value: PromiseState) -> Self {
        self.base.with::<PromiseState, 0, 2, { BitFieldPromiseState::MASK_PROMISE_STATE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn async_task_id(self) -> u32 {
        self.base.get::<u32, 5, 26, { BitFieldU32_5::MASK_U32 }, { BIT_FIELD_SHIFT_5 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_async_task_id(self, value: u32) -> Self {
        self.base.with_u32::<5, 26, { BitFieldU32_5::MASK_U32 }, { BitFieldU32_5::MAX }, { BIT_FIELD_SHIFT_5 }>(value)
    }
}

impl JSPromise {
    pub const INVALID_ASYNC_TASK_ID: u32 = 0;
}

impl JSPromiseFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl New<u32> for JSPromiseFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSPromiseFlags::from_u32(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseConstructor {
    pub base: JSFunctionWithPrototype,
}

impl JSPromise {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn reactions_or_result(this: *const Self) -> TaggedUnion<UnionPromiseReaction, TaggedObject> {
        (*this).reactions_or_result.load_3()
    }

    #[inline]
    pub unsafe fn set_reactions_or_result(
        this: *mut Self,
        value: TaggedUnion<UnionPromiseReaction, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionPromiseReaction>>::store_heap_object_ptr_2(
            &raw mut (*this).reactions_or_result,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPromiseFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPromiseFlags) {
        SmiBitFieldMember::<JSPromiseFlags>::store(&raw mut (*this).flags, value);
    }

    /// [is_native_resolver_invoked]: This is a part of simpler anti double
    /// settlement mechanism for native promises unlike the "promiseOrEmpty"
    /// machinery required by the spec for JavaScript promises.
    /// https://tc39.es/ecma262/#sec-createresolvingfunctions
    /// Returns true if v8::Resolver::Resolve() or reject() was called for this
    /// promise.
    #[inline]
    pub unsafe fn is_native_resolver_invoked(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 2, 1, { BitFieldBool2U32::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_native_resolver_invoked(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 2, 1, { BitFieldBool2U32::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0, 0, 0>(value),
        );
    }

    /// [has_handler]: Whether this promise has a reject handler or not.
    #[inline]
    pub unsafe fn has_handler(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 3, 1, { BitFieldBool3U32::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 3, 1, { BitFieldBool3U32::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0, 0, 0>(value),
        );
    }

    /// [is_silent]: Whether this promise should cause the debugger to pause when
    /// rejected.
    #[inline]
    pub unsafe fn is_silent(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 4, 1, { BitFieldBool4U32::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_is_silent(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 4, 1, { BitFieldBool4U32::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value),
        );
    }

    /// Computes next valid async task ID, silently wrapping around max
    /// value and skipping invalid (zero) ID.
    #[inline]
    pub unsafe fn get_next_async_task_id(mut async_task_id: u32) -> u32 {
        loop {
            async_task_id = async_task_id.wrapping_add(1);
            async_task_id &= BitFieldU32_5::MAX;
            if async_task_id != Self::INVALID_ASYNC_TASK_ID {
                break;
            }
        }
        async_task_id
    }

    #[inline]
    pub unsafe fn has_async_task_id(this: *const Self) -> bool {
        Self::async_task_id(this) != Self::INVALID_ASYNC_TASK_ID
    }

    #[inline]
    pub unsafe fn async_task_id(this: *const Self) -> u32 { Self::flags(this).async_task_id() }

    #[inline]
    pub unsafe fn set_async_task_id(this: *mut Self, id: u32) {
        Self::set_flags(this, Self::flags(this).with_async_task_id(id));
    }

    /// [result]: Checks that the promise is settled and returns the result.
    #[inline]
    pub unsafe fn result(this: *const Self) -> TaggedObject { Self::reactions_or_result(this).base }

    /// [reactions]: Checks that the promise is pending and returns the reactions.
    #[inline]
    pub unsafe fn reactions(this: *const Self) -> TaggedObject { Self::reactions_or_result(this).base }
}

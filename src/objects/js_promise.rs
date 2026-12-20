// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-promise-inl.h, src/objects/js-promise.h

use crate::include::v8_promise::{Promise, Promise_PromiseState};
use crate::src::base::bit_field::{
    BitField_PromiseState_0_2, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_4_1, BitField_u32_5_26,
    base_kShift_148a0, base_kShift_185f4, base_kShift_26d4c, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::JSObjectWithEmbedderSlots;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::Union_Smi_79d6;

impl JSPromise {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn reactions_or_result(this: *const Self) -> internal_Tagged_351e1<Union_Smi_79d6, Tagged_Object> {
        (*this).reactions_or_result_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_reactions_or_result(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_79d6, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_79d6>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).reactions_or_result_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPromise_Flags { (*this).flags_.internal_load_const_7f269() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPromise_Flags) {
        SmiBitFieldMember::<JSPromise_Flags>::internal_store_Flags_782a9(&raw mut (*this).flags_, value);
    }

    /// [is_native_resolver_invoked]: This is a part of simpler anti double
    /// settlement mechanism for native promises unlike the "promiseOrEmpty"
    /// machinery required by the spec for JavaScript promises.
    /// https://tc39.es/ecma262/#sec-createresolvingfunctions
    /// Returns true if v8::Resolver::Resolve() or Reject() was called for this
    /// promise.
    #[inline]
    pub unsafe fn is_native_resolver_invoked(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn set_is_native_resolver_invoked(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_1409d::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    /// [has_handler]: Whether this promise has a reject handler or not.
    #[inline]
    pub unsafe fn has_handler(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_1409d::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    /// [is_silent]: Whether this promise should cause the debugger to pause when
    /// rejected.
    #[inline]
    pub unsafe fn is_silent(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn set_is_silent(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_1409d::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                    value,
                ),
        );
    }

    /// Computes next valid async task ID, silently wrapping around max
    /// value and skipping invalid (zero) ID.
    #[inline]
    pub unsafe fn GetNextAsyncTaskId(mut async_task_id: u32) -> u32 {
        loop {
            async_task_id = async_task_id.wrapping_add(1);
            async_task_id &= BitField_u32_5_26::base_kMax_25d48;
            if async_task_id != Self::kInvalidAsyncTaskId {
                break;
            }
        }
        async_task_id
    }

    #[inline]
    pub unsafe fn has_async_task_id(this: *const Self) -> bool {
        Self::async_task_id(this) != Self::kInvalidAsyncTaskId
    }

    #[inline]
    pub unsafe fn async_task_id(this: *const Self) -> u32 { Self::flags(this).async_task_id() }

    #[inline]
    pub unsafe fn set_async_task_id(this: *mut Self, id: u32) {
        Self::set_flags(this, Self::flags(this).with_async_task_id(id));
    }

    /// [result]: Checks that the promise is settled and returns the result.
    #[inline]
    pub unsafe fn result(this: *const Self) -> Tagged_Object { Self::reactions_or_result(this).base }

    /// [reactions]: Checks that the promise is pending and returns the reactions.
    #[inline]
    pub unsafe fn reactions(this: *const Self) -> Tagged_Object { Self::reactions_or_result(this).base }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromise {
    pub base: JSObjectWithEmbedderSlots,
    /// Smi 0 terminated list of PromiseReaction objects in case the JSPromise
    /// was not settled yet, otherwise the result.
    pub reactions_or_result_: TaggedMember<Union_Smi_79d6>,
    pub flags_: SmiBitFieldMember<JSPromise_Flags>,
}
const _: () = assert!(Promise::kPending as i32 == 0);
const _: () = assert!(Promise::kFulfilled as i32 == 1);
const _: () = assert!(Promise::kRejected as i32 == 2);

impl JSPromise {
    pub const kInvalidAsyncTaskId: u32 = 0;
}

/// Flags layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromise_Flags {
    pub base: BitFieldGroup<JSPromise_Flags, u32>,
}

impl JSPromise_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn status(self) -> Promise_PromiseState {
        self.base.internal_get_const_64_3de9d::<0, 2, { BitField_PromiseState_0_2::base_kMask_0f890 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_status(self, value: Promise_PromiseState) -> Self {
        self.base.with_BitField_PromiseState_0_2(value)
    }

    #[inline]
    pub unsafe fn async_task_id(self) -> u32 {
        self.base.internal_get_const_64_3de9d::<5, 26, { BitField_u32_5_26::base_kMask_1f547 }, { base_kShift_aba77 }>()
    }

    #[inline]
    pub unsafe fn with_async_task_id(self, value: u32) -> Self { self.base.with_BitField_u32_5_26(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseConstructor {
    pub base: JSFunctionWithPrototype,
}

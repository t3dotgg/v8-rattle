// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-promise-inl.h, src/objects/js-promise.h

use crate::include::v8_promise::Promise_PromiseState;
use crate::src::base::bit_field::BitField_u32_5_26;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_71816;
use crate::src::objects::js_function::JSFunctionWithPrototype;
use crate::src::objects::js_objects::JSObjectWithEmbedderSlots;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_5473, Tagged_Object};
use crate::src::objects::tagged_field::{TaggedMember_d500, internal_SmiBitFieldMember_Flags_2f7be};

impl JSPromise {
    #[inline]
    pub unsafe fn reactions_or_result(this: *const Self) -> Tagged_5473 { (*this).reactions_or_result_.load() }

    #[inline]
    pub unsafe fn set_reactions_or_result(this: *mut Self, value: Tagged_5473, mode: WriteBarrierMode) {
        TaggedMember_d500::store(
            &raw mut (*this).reactions_or_result_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSPromise_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSPromise_Flags) {
        internal_SmiBitFieldMember_Flags_2f7be::store(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn is_native_resolver_invoked(this: *const Self) -> bool {
        Self::flags(this).base.get_BitField_bool_2_1()
    }

    #[inline]
    pub unsafe fn set_is_native_resolver_invoked(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_2_1(value));
    }

    #[inline]
    pub unsafe fn has_handler(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_3_1() }

    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn is_silent(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_4_1() }

    #[inline]
    pub unsafe fn set_is_silent(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_4_1(value));
    }

    // static
    #[inline]
    pub unsafe fn GetNextAsyncTaskId(mut async_task_id: u32) -> u32 {
        loop {
            async_task_id = async_task_id.wrapping_add(1);
            async_task_id &= BitField_u32_5_26::kMax;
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

    #[inline]
    pub unsafe fn result(this: *const Self) -> Tagged_Object { Self::reactions_or_result(this).base }

    #[inline]
    pub unsafe fn reactions(this: *const Self) -> Tagged_Object { Self::reactions_or_result(this).base }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromise {
    pub base: JSObjectWithEmbedderSlots,
    // Smi 0 terminated list of PromiseReaction objects in case the JSPromise
    // was not settled yet, otherwise the result.
    pub reactions_or_result_: TaggedMember_d500,
    pub flags_: internal_SmiBitFieldMember_Flags_2f7be,
}

impl JSPromise {
    pub const kInvalidAsyncTaskId: u32 = 0;
}

// Flags layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromise_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_71816,
}

impl JSPromise_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_71816::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_71816::new() } }

    #[inline]
    pub unsafe fn status(self) -> Promise_PromiseState { self.base.get_BitField_PromiseState_0_2() }

    #[inline]
    pub unsafe fn with_status(self, value: Promise_PromiseState) -> Self {
        self.base.with_BitField_PromiseState_0_2(value)
    }

    #[inline]
    pub unsafe fn async_task_id(self) -> u32 { self.base.get_BitField_u32_5_26() }

    #[inline]
    pub unsafe fn with_async_task_id(self, value: u32) -> Self { self.base.with_BitField_u32_5_26(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSPromiseConstructor {
    pub base: JSFunctionWithPrototype,
}

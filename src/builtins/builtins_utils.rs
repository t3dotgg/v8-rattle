// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-utils-inl.h, src/builtins/builtins-utils.h

use crate::src::execution::arguments::JavaScriptArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    Handle_HeapObject, Handle_JSAny, Handle_JSFunction, Handle_JSReceiver, Handle_Object, Handle_String_,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::tagged::Tagged_Object;

impl BuiltinArguments {
    #[inline]
    pub unsafe fn atOrUndefined(this: *const Self, isolate: *mut Isolate, index: i32) -> Handle_Object {
        if index >= (*this).length() {
            return Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        Self::at_Object(this, index)
    }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> Handle_JSAny {
        Handle_JSAny::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            Self::kReceiverIndex,
        ))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> Handle_JSFunction {
        Handle_JSFunction::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            Self::kTargetIndex,
        ))
    }

    #[inline]
    pub unsafe fn new_target(this: *const Self) -> Handle_HeapObject {
        Handle_HeapObject::new_JSFunction(Handle_JSFunction::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            Self::kNewTargetIndex,
        )))
    }
}

// Arguments object passed to C++ builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArguments {
    pub base: JavaScriptArguments,
}

impl BuiltinArguments {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        Self { base: JavaScriptArguments::new(length, arguments) }
    }

    // Zero index states for receiver.
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ))
    }

    // Zero index states for receiver.
    #[inline]
    pub unsafe fn at_JSReceiver(this: *const Self, index: i32) -> Handle_JSReceiver {
        Handle_JSReceiver::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ))
    }

    #[inline]
    pub unsafe fn at_Object(this: *const Self, index: i32) -> Handle_Object {
        Handle_Object::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ))
    }

    #[inline]
    pub unsafe fn at_String_(this: *const Self, index: i32) -> Handle_String_ {
        Handle_String_::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ))
    }

    #[inline]
    pub unsafe fn at_JSAny(this: *const Self, index: i32) -> Handle_JSAny {
        Handle_JSAny::new_usize_ptr(JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ))
    }

    // Zero index states for receiver.
    #[inline]
    pub unsafe fn set_at(this: *mut Self, index: i32, value: Tagged_Object) {
        *JavaScriptArguments::address_of_arg_at(
            this as *const JavaScriptArguments,
            index.wrapping_add(Self::kArgsIndex),
        ) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn address_of_receiver(this: *const Self) -> *mut usize {
        JavaScriptArguments::address_of_arg_at(this as *const JavaScriptArguments, Self::kReceiverIndex)
    }

    // Note: this should return the address after the receiver,
    // even when length() == 1.
    #[inline]
    pub unsafe fn address_of_first_argument(this: *const Self) -> *mut usize {
        JavaScriptArguments::address_of_arg_at_or_end(this as *const JavaScriptArguments, Self::kFirstArgsIndex)
    }

    pub const kNewTargetIndex: i32 = 0;

    pub const kTargetIndex: i32 = 1;

    pub const kNumExtraArgs: i32 = 3;

    pub const kNumExtraArgsWithReceiver: i32 = Self::kNumExtraArgs + 1;

    pub const kArgsIndex: i32 = Self::kNumExtraArgs;

    pub const kReceiverIndex: i32 = Self::kArgsIndex;

    pub const kFirstArgsIndex: i32 = Self::kArgsIndex + 1;

    // Gets the total number of arguments including the receiver (but
    // excluding extra arguments).
    #[inline]
    pub unsafe fn length(self) -> i32 { self.base.length().wrapping_sub(Self::kNumExtraArgs) }

    #[inline]
    pub unsafe fn ulength(self) -> u32 { self.length() as u32 }

    #[inline]
    pub unsafe fn argc_without_receiver(self) -> u32 { self.ulength().wrapping_sub(1) }
}

// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-utils-inl.h, src/builtins/builtins-utils.h

use crate::src::execution::arguments::Arguments;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;

impl BuiltinArguments {
    // Include the non-inl header before the rest of the headers.

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn atOrUndefined(self, isolate: *mut Isolate, index: i32) -> Handle<Object> {
        if index >= self.length() {
            return Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        self.at::<Object>(index)
    }

    #[inline]
    pub unsafe fn receiver(self) -> Handle<JSAny> {
        Handle::<JSAny>::new_usize_ptr(self.base.address_of_arg_at(Self::kReceiverIndex))
    }

    #[inline]
    pub unsafe fn target(self) -> Handle<JSFunction> {
        Handle::<JSFunction>::new_usize_ptr(self.base.address_of_arg_at(Self::kTargetIndex))
    }

    #[inline]
    pub unsafe fn new_target(self) -> Handle<HeapObject> {
        Handle::<HeapObject>::new_T_172::<JSFunction>(Handle::<JSFunction>::new_usize_ptr(
            self.base.address_of_arg_at(Self::kNewTargetIndex),
        ))
    }
}

/// Arguments object passed to C++ builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArguments {
    pub base: Arguments<1>,
}

impl BuiltinArguments {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        // Check we have at least the receiver.
        Self { base: Arguments::<1>::new(length, arguments) }
    }

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn op_index(self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*self.base.address_of_arg_at(index.wrapping_add(Self::kArgsIndex)))
    }

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn at<S: Copy>(self, index: i32) -> Handle<S> {
        Handle::<S>::new_usize_ptr(self.base.address_of_arg_at(index.wrapping_add(Self::kArgsIndex)))
    }

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn set_at(this: *mut Self, index: i32, value: Tagged_Object) {
        *(*this).base.address_of_arg_at(index.wrapping_add(Self::kArgsIndex)) = value.base.ptr();
    }

    #[inline]
    pub unsafe fn address_of_receiver(self) -> *mut usize { self.base.address_of_arg_at(Self::kReceiverIndex) }

    /// Note: this should return the address after the receiver,
    /// even when length() == 1.
    #[inline]
    pub unsafe fn address_of_first_argument(self) -> *mut usize {
        self.base.address_of_arg_at_or_end(Self::kFirstArgsIndex)
    }

    pub const kNewTargetIndex: i32 = 0;

    pub const kTargetIndex: i32 = 1;

    pub const kNumExtraArgs: i32 = 3;

    pub const kNumExtraArgsWithReceiver: i32 = Self::kNumExtraArgs + 1;

    pub const kArgsIndex: i32 = Self::kNumExtraArgs;

    pub const kReceiverIndex: i32 = Self::kArgsIndex;

    /// Skip receiver.
    pub const kFirstArgsIndex: i32 = Self::kArgsIndex + 1;

    /// Gets the total number of arguments including the receiver (but
    /// excluding extra arguments).
    #[inline]
    pub unsafe fn length(self) -> i32 { self.base.length().wrapping_sub(Self::kNumExtraArgs) }

    #[inline]
    pub unsafe fn ulength(self) -> u32 { self.length() as u32 }

    #[inline]
    pub unsafe fn argc_without_receiver(self) -> u32 { self.ulength().wrapping_sub(1) }
}

const _: () = assert!(BuiltinArguments::kNewTargetIndex == BuiltinExitFrameConstants::kNewTargetIndex);

const _: () = assert!(BuiltinArguments::kTargetIndex == BuiltinExitFrameConstants::kTargetIndex);

const _: () = assert!(BuiltinArguments::kNumExtraArgs == BuiltinExitFrameConstants::kNumExtraArgs);

const _: () =
    assert!(BuiltinArguments::kNumExtraArgsWithReceiver == BuiltinExitFrameConstants::kNumExtraArgsWithReceiver);

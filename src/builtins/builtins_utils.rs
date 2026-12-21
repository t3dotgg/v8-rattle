// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-utils-inl.h, src/builtins/builtins-utils.h

use crate::src::execution::arguments::JavaScriptArguments;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};

/// Arguments object passed to C++ builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinArguments {
    pub base: JavaScriptArguments,
}

rt::derives!(BuiltinArguments, base: JavaScriptArguments);

impl BuiltinArguments {
    #[inline]
    pub unsafe fn new(length: i32, arguments: Ptr<usize>) -> Self {
        // Check we have at least the receiver.
        // DCHECK_LE(1, this->length());
        // DCHECK(Tagged<Object>((*at(0)).ptr()).is_object());
        Self { base: JavaScriptArguments::new(length, arguments) }
    }

    /// Zero index states for receiver.
    #[inline]
    // DCHECK_LT(index, length());
    pub unsafe fn index(self, index: i32) -> TaggedObject {
        TaggedObject::with_usize(*self.address_of_arg_at(index.wrapping_add(Self::ARGS_INDEX)))
    }

    /// Zero index states for receiver.
    #[inline]
    // DCHECK_LT(index, length());
    pub unsafe fn at<T: Copy>(self, index: i32) -> T
    where
        T: New,
    {
        <T as New>::new(self.address_of_arg_at(index.wrapping_add(Self::ARGS_INDEX)))
    }

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn set_at(&self, index: i32, value: TaggedObject) {
        rt::dcheck!(index < self.length());
        *self.address_of_arg_at(index.wrapping_add(Self::ARGS_INDEX)).m() = value.ptr();
    }

    #[inline]
    pub unsafe fn address_of_receiver(self) -> Ptr<usize> { self.address_of_arg_at(Self::RECEIVER_INDEX) }

    /// Note: this should return the address after the receiver,
    /// even when length() == 1.
    #[inline]
    pub unsafe fn address_of_first_argument(self) -> Ptr<usize> {
        self.address_of_arg_at_or_end(Self::FIRST_ARGS_INDEX)
    }

    pub const NEW_TARGET_INDEX: i32 = 0;

    pub const TARGET_INDEX: i32 = 1;

    pub const NUM_EXTRA_ARGS: i32 = 3;

    pub const NUM_EXTRA_ARGS_WITH_RECEIVER: i32 = Self::NUM_EXTRA_ARGS + 1;

    pub const ARGS_INDEX: i32 = Self::NUM_EXTRA_ARGS;

    pub const RECEIVER_INDEX: i32 = Self::ARGS_INDEX;

    /// Skip receiver.
    pub const FIRST_ARGS_INDEX: i32 = Self::ARGS_INDEX + 1;

    /// Gets the total number of arguments including the receiver (but
    /// excluding extra arguments).
    #[inline]
    pub unsafe fn length(self) -> i32 { self.base.length().wrapping_sub(Self::NUM_EXTRA_ARGS) }

    #[inline]
    pub unsafe fn ulength(self) -> u32 { self.length() as u32 }

    #[inline]
    pub unsafe fn argc_without_receiver(self) -> u32 { self.ulength().wrapping_sub(1) }
}

pub trait New: Sized {
    unsafe fn new(location: Ptr<usize>) -> Self;
}

const _: () = assert!(BuiltinArguments::NEW_TARGET_INDEX == BuiltinExitFrameConstants::NEW_TARGET_INDEX);

const _: () = assert!(BuiltinArguments::TARGET_INDEX == BuiltinExitFrameConstants::TARGET_INDEX);

const _: () = assert!(BuiltinArguments::NUM_EXTRA_ARGS == BuiltinExitFrameConstants::NUM_EXTRA_ARGS);

const _: () =
    assert!(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER == BuiltinExitFrameConstants::NUM_EXTRA_ARGS_WITH_RECEIVER);

impl BuiltinArguments {
    // Include the non-inl header before the rest of the headers.

    /// Zero index states for receiver.
    #[inline]
    pub unsafe fn at_or_undefined(self, isolate: Ptr<Isolate>, index: i32) -> Handle<Object> {
        if index >= self.length() {
            return Handle::from_handle(isolate.factory().undefined_value());
        }
        self.at::<Handle<Object>>(index)
    }

    #[inline]
    pub unsafe fn receiver(self) -> Handle<JSAny> {
        Handle::with_location(self.address_of_arg_at(Self::RECEIVER_INDEX))
    }

    #[inline]
    pub unsafe fn target(self) -> Handle_2<JSFunction> {
        Handle_2::with_location(self.address_of_arg_at(Self::TARGET_INDEX))
    }

    #[inline]
    pub unsafe fn new_target(self) -> Handle_2<HeapObject> {
        Handle_2::from_handle(Handle_2::<JSFunction>::with_location(self.address_of_arg_at(Self::NEW_TARGET_INDEX)))
    }
}

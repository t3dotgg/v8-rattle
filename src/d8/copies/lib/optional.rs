//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use std::marker::PhantomData;
use crate::include::v8_context::ContextScope;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::optional::{
    OptionalContextScope, OptionalDestructBaseTrue, OptionalMoveBaseI8UniqueArray, OptionalMoveBaseTrue,
    OptionalUtf8Value, __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base,
    __optional_move_assign_base, __optional_storage_base, optional, optional_3,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::base::unique_array::UniqueArray;
use crate::src::d8::copies::lib::memory::__construct_at_isolate_ref;
use rt::{Place as _, Ptr, Text as _};

impl __optional_destruct_base<ContextScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_context_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<SharedValueConveyor> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_shared_value_conveyor(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<Utf8Value> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_utf8_value(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<UniqueArray<i8>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn construct_with_in_place_t(&self, p1: in_place_t, __args: Ptr<UniqueArray<i8>>) {
        self.__val.construct(__args);
        self.m().__engaged = true;
    }
}

impl OptionalDestructBaseTrue<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_string(p1: in_place_t, __args: Ptr<string>) -> Self {
        Self { __val: __args.to_basic_string_view(), __engaged: true }
    }
}

impl __optional_storage_base<string_view, OptionalDestructBaseTrue<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_char_traits(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: OptionalDestructBaseTrue::<string_view>::with_in_place_t_string(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<Utf8Value, __optional_destruct_base<Utf8Value>> {
    #[inline]
    pub unsafe fn __construct_isolate(&self, __args: Ptr<Isolate>, __args_2: Local<String>) {
        __construct_at_isolate_ref(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_copy_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>>::with_in_place_t_and__i8_char_traits(p1, p2) }
    }
}

impl OptionalMoveBaseTrue<string_view, __optional_copy_base<string_view>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: __optional_copy_base::<string_view>::with_in_place_t_and__i8_2(p1, p2), _of: PhantomData }
    }
}

impl __optional_copy_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self {
            base: OptionalMoveBaseTrue::<string_view, __optional_copy_base<string_view>>::with_in_place_t_and__i8_2(
                p1, p2,
            ),
        }
    }
}

impl __optional_move_assign_base<string_view> {
    #[inline]
    pub unsafe fn with_in_place_t_and__i8_2(p1: in_place_t, p2: Ptr<string>) -> Self {
        Self { base: __optional_copy_assign_base::<string_view>::with_in_place_t_and__i8_2(p1, p2) }
    }
}

impl optional_3<string_view> {
    #[inline]
    pub unsafe fn from_value_string(__v: Ptr<string>) -> Self {
        Self { base: __optional_move_assign_base::<string_view>::with_in_place_t_and__i8_2(IN_PLACE, __v) }
    }
}

impl OptionalUtf8Value {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Ptr<Isolate>>, __args_2: Ptr<Local<String>>) -> Ptr<Utf8Value> {
        __optional_destruct_base::<Utf8Value>::reset_utf8_value(&self.base);
        __optional_storage_base::<Utf8Value, __optional_destruct_base<Utf8Value>>::__construct_isolate(
            &self.base, *__args, *__args_2,
        );
        __optional_storage_base::<Utf8Value, __optional_destruct_base<Utf8Value>>::__get_mut(&self.base)
    }
}

impl rt::Destroy for OptionalContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalContextScope) { OptionalContextScope::destroy(&*this) }
}

rt::leads!(OptionalUtf8Value => Utf8Value, |this| this.arrow());

impl rt::Destroy for optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>) {
        optional::<UniqueArray<i8>, OptionalMoveBaseI8UniqueArray>::destroy(&*this)
    }
}

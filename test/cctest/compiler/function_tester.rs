// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/compiler/function-tester.cc, test/cctest/compiler/function-tester.h

use crate::include::v8_object;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_le};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins_utils::New;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::union::Number;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{InitializedHandleScope, compile_run_str, optimize};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub base: InitializedHandleScope,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
    pub flags: u32,
}

rt::derives!(FunctionTester, base: InitializedHandleScope);

impl FunctionTester {
    #[inline]
    pub unsafe fn destroy(&self) { InitializedHandleScope::destroy(self); }

    #[inline]
    pub unsafe fn call(&self) -> MaybeHandle<Object> {
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::new(),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_false(&self, arg1: Handle_2<False>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_false(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_2_args_fixed_array(
        &self,
        arg1: Handle_2<FixedArray>,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_2),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_array(&self, arg1: Handle_2<FixedArray>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_2_args_fixed_double_array(
        &self,
        arg1: Handle_2<FixedDoubleArray>,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_double_array(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_2),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_heap_number(&self, arg1: Handle_2<HeapNumber>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_internalized_string(&self, arg1: Handle_2<InternalizedString>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_function(&self, arg1: Handle_2<JSFunction>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_js_function(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_object(
        &self,
        arg1: Handle_2<JSObject>,
        args: Handle_2<Name>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_js_object(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_proxy(&self, arg1: Handle_2<JSProxy>, args: Handle_2<Name>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_js_proxy(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_map_fixed_array(
        &self,
        arg1: Handle_2<Map>,
        args: Handle_2<FixedArray>,
        args_2: Handle_2<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_map(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(args_2),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_map_heap_object(
        &self,
        arg1: Handle_2<Map>,
        args: Handle_2<HeapObject>,
        args_2: Handle_2<FixedArrayBase>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_map(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_heap_object(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array_base(args_2),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_name(&self, arg1: Handle_2<Name>, args: Handle_2<Map>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_name(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_map(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_null(&self, arg1: Handle_2<Null>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_null(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_4_args(
        &self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (4usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 5] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_4),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_3_args(
        &self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_arg_object(
        &self,
        arg1: Handle<Object>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_arg_object_2(
        &self,
        arg1: Handle<Object>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object(&self, arg1: Handle<Object>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_arg_smi(&self, arg1: Handle<Smi>, args: Handle<Object>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_7_args(
        &self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
        args_3: Handle<Smi>,
        args_4: Handle<Smi>,
        args_5: Handle<Smi>,
        args_6: Handle<Smi>,
        args_7: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (7usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 8] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_2),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_3),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_4),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_5),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_6),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_7),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_3_args_2(
        &self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_2),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_3),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_2_args_smi(
        &self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_2),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_with_arg_smi_2(&self, arg1: Handle<Smi>, args: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi(&self, arg1: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string_string(
        &self,
        arg1: Handle_2<String>,
        args: Handle_2<String>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_string(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_string(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string(&self, arg1: Handle_2<String>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_string(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_symbol(&self, arg1: Handle_2<Symbol>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_symbol(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_true(&self, arg1: Handle_2<True>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_true(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_undefined(&self, arg1: Handle_2<Undefined>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_undefined(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_number(&self, arg1: Handle<Number>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_number(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_checked<T_2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        args: Handle<T>,
        args_2: Handle<U>,
    ) -> DirectHandle<T_2, V>
    where
        Self: Call<T, U, Handle<T>, Handle<U>>,
        V: New,
    {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            <Self as Call<T, U, Handle<T>, Handle<U>>>::call(self, args, args_2).to_handle_checked_2(),
        );
        cast::<T_2, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_smi<T: Copy, U: Copy>(&self, args: Handle<Smi>) -> DirectHandle<T, U>
    where
        U: New,
    {
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle(self.call_with_arg1_smi(args).to_handle_checked_2());
        cast::<T, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_object(&self, args: Handle<Object>) -> DirectHandle<Smi, Handle<Smi>> {
        let result =
            DirectHandle::<Object, Handle<Object>>::from_handle(self.call_with_arg1_object(args).to_handle_checked_2());
        cast::<Smi, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_2(&self) -> DirectHandle<Smi, Handle<Smi>> {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(self.call().to_handle_checked_2());
        cast::<Smi, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn check_call_with_object_and_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
    ) {
        self.check_call_with_object_and_object_and_object_and_object(expected, a, b, c, self.undefined());
    }

    #[inline]
    pub unsafe fn check_call_with_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: Handle<Object>,
        b: Handle<Object>,
    ) {
        self.check_call_with_object_and_object_and_object(expected, a, b, self.undefined());
    }

    #[inline]
    pub unsafe fn check_call_with_object(&self, expected: DirectHandle<Object, Handle<Object>>, a: Handle<Object>) {
        self.check_call_with_object_and_object(expected, a, self.undefined());
    }

    #[inline]
    pub unsafe fn check_call(&self, expected: DirectHandle<Object, Handle<Object>>) {
        self.check_call_with_object(expected, self.undefined());
    }

    #[inline]
    pub unsafe fn check_true(&self, a: Handle<Object>, b: Handle<Object>) {
        self.check_call_with_object_and_object(DirectHandle::from_handle(self.true_value()), a, b);
    }

    #[inline]
    pub unsafe fn check_true_with_object(&self, a: Handle<Object>, b: Handle<Object>, c: Handle<Object>) {
        self.check_call_with_object_and_object_and_object(DirectHandle::from_handle(self.true_value()), a, b, c);
    }

    #[inline]
    pub unsafe fn check_true_with_object_and_object(
        &self,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        self.check_call_with_object_and_object_and_object_and_object(
            DirectHandle::from_handle(self.true_value()),
            a,
            b,
            c,
            d,
        );
    }

    #[inline]
    pub unsafe fn check_false(&self, a: Handle<Object>, b: Handle<Object>) {
        self.check_call_with_object_and_object(DirectHandle::from_handle(self.false_value()), a, b);
    }

    #[inline]
    pub unsafe fn build_function(&self, ret: Ptr<string>, param_count: i32) {
        *ret.m() = string::with_value(c"(function(".p(), rt::zeroed!(allocator<i8>));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            ret.add_assign_i8(b'a' as i8);
            for i in 1..param_count {
                ret.add_assign_i8(b',' as i8);
                ret.add_assign_i8((b'a' as i32).wrapping_add(i) as i8);
            }
        }
        ret.add_assign_2(c"){})".p());
        core::mem::forget(_function_string);
    }
}

impl rt::Destroy for FunctionTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTester) { FunctionTester::destroy(&*this) }
}

rt::forward!(FunctionTester as Call<Object, Object, Handle<Object>, Handle<Object>>: call(&self, arg1: Handle<Object>, args: Handle<Object>) -> MaybeHandle<Object> = Self::call_with_arg1_with_arg_object);
rt::forward!(FunctionTester as Call<Object, Smi, Handle<Object>, Handle<Smi>>: call(&self, arg1: Handle<Object>, args: Handle<Smi>) -> MaybeHandle<Object> = Self::call_with_arg1_with_arg_object_2);
rt::forward!(FunctionTester as Call<Smi, Object, Handle<Smi>, Handle<Object>>: call(&self, arg1: Handle<Smi>, args: Handle<Object>) -> MaybeHandle<Object> = Self::call_with_arg1_with_arg_smi);
rt::forward!(FunctionTester as Call<Smi, Smi, Handle<Smi>, Handle<Smi>>: call(&self, arg1: Handle<Smi>, args: Handle<Smi>) -> MaybeHandle<Object> = Self::call_with_arg1_with_arg_smi_2);

pub trait Call<T, U, Arg1, Args0>: Sized {
    unsafe fn call(&self, arg1: Arg1, args: Args0) -> MaybeHandle<Object>;
}

impl FunctionTester {
    pub unsafe fn construct(&self, source: Ptr<i8>, flags: u32) {
        InitializedHandleScope::construct(self, Ptr::null());
        self.m().isolate = self.main_isolate();
        V8_FLAGS.allow_natives_syntax.set(true);
        self.m().function = self.new_function(source);
        self.m().flags = flags;
        self.compile(self.function);
        let supported_flags = OptimizedCompilationInfo::INLINING;
        check_eq!(0, self.flags & !supported_flags, c"0u == flags_ & ~supported_flags");
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn construct_with_code(&self, code: DirectHandle<Code>, param_count: i32) {
        InitializedHandleScope::construct(self, Ptr::null());
        self.m().isolate = self.main_isolate();
        self.m().function = {
            V8_FLAGS.allow_natives_syntax.set(true);
            rt::object!(string, t = self.build_function(param_count));
            self.new_function(t.c_str())
        };
        self.m().flags = 0;
        check_le!(0, param_count, c"0 <= param_count");
        self.compile(self.function);
        self.function.update_code(self.isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn check_throws(&self, a: Handle<Object>) {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_object(a));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_with_object(&self, a: Handle<Object>, b: Handle<Object>) {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_with_arg_object(a, b));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_return_message(&self, a: Handle<Object>, b: Handle<Object>) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_with_arg_object(a, b));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!try_catch.message().base.is_empty(), c"!try_catch.Message().IsEmpty()");
        try_catch.message()
    }

    pub unsafe fn check_call_with_object_and_object_and_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            self.call_with_arg1_with_3_args(a, b, c, d).to_handle_checked_2(),
        );
        check!(
            Object::same_value(expected.deref_object(), result.deref_object()),
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn new_function(&self, source: Ptr<i8>) -> Handle_2<JSFunction> {
        cast::<JSFunction, JSReceiver, _, _>(Utils::open_handle_function(
            Local::<Function>::cast(compile_run_str(source)).deref(),
        ))
    }

    pub unsafe fn new_object(&self, source: Ptr<i8>) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(cast::<JSObject, JSReceiver, _, Handle_2<JSObject>>(Utils::open_handle_object(
            Local::<v8_object::Object>::cast(compile_run_str(source)).deref(),
        )))
    }

    pub unsafe fn val(&self, string: Ptr<i8>) -> Handle_2<String> {
        self.isolate.factory().internalize_utf8_string(string_view::from_value(string))
    }

    pub unsafe fn val_f64(&self, value: f64) -> Handle<Object> {
        Handle::from_handle_number(self.isolate.factory().new_number_young(value))
    }

    pub unsafe fn infinity(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_heap_number(self.isolate.factory().infinity_value())
    }

    pub unsafe fn minus_infinity(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(self.val_f64(-f64::INFINITY))
    }

    pub unsafe fn nan(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_heap_number(self.isolate.factory().nan_value())
    }

    pub unsafe fn undefined(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().undefined_value()) }

    pub unsafe fn null(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_null(self.isolate.factory().null_value())
    }

    pub unsafe fn true_value(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().true_value()) }

    pub unsafe fn false_value(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().false_value()) }

    pub unsafe fn compile(&self, f: Handle_2<JSFunction>) -> Handle_2<JSFunction> {
        rt::object!(zone = Zone::construct(self.isolate.allocator(), c"Compile".p()));
        optimize(f, zone, self.isolate, self.flags)
    }
}

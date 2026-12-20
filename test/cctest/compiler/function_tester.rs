// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/compiler/function-tester.cc, test/cctest/compiler/function-tester.h

use crate::include::{v8_isolate, v8_object};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_2, check_le_2};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleHeapNumber};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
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
use crate::src::objects::union::Union;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{InitializedHandleScope, compile_run_str, optimize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub base: InitializedHandleScope,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
    pub flags: u32,
}

impl FunctionTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InitializedHandleScope::destroy(this as *mut InitializedHandleScope); }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::new(),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_false(this: *mut Self, arg1: Handle<False>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_false(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_array_smi(
        this: *mut Self,
        arg1: Handle<FixedArray>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_handle_fixed_array(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            DirectHandle::<Object>::from_handle_smi(args_3),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_array_fixed_array(
        this: *mut Self,
        arg1: Handle<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_fixed_array(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_double_array(
        this: *mut Self,
        arg1: Handle<FixedDoubleArray>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_handle_fixed_double_array(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            DirectHandle::<Object>::from_handle_smi(args_3),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_heap_number(this: *mut Self, arg1: Handle<HeapNumber>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_heap_number(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_internalized_string(
        this: *mut Self,
        arg1: Handle<InternalizedString>,
    ) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_internalized_string(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_function(this: *mut Self, arg1: Handle<JSFunction>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_js_function(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_object(
        this: *mut Self,
        arg1: Handle<JSObject>,
        args: Handle<Name>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_js_object(arg1), DirectHandle::<Object>::from_handle_name(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_proxy(
        this: *mut Self,
        arg1: Handle<JSProxy>,
        args: Handle<Name>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_js_proxy(arg1), DirectHandle::<Object>::from_handle_name(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_map_fixed_array(
        this: *mut Self,
        arg1: Handle<Map>,
        args: Handle<FixedArray>,
        args_3: Handle<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_handle_map(arg1),
            DirectHandle::<Object>::from_handle_fixed_array(args),
            DirectHandle::<Object>::from_handle_fixed_array(args_3),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_map_heap_object(
        this: *mut Self,
        arg1: Handle<Map>,
        args: Handle<HeapObject>,
        args_3: Handle<FixedArrayBase>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_handle_map(arg1),
            DirectHandle::<Object>::from_handle_heap_object(args),
            DirectHandle::<Object>::from_handle_fixed_array_base(args_3),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_name(this: *mut Self, arg1: Handle<Name>, args: Handle<Map>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_name(arg1), DirectHandle::<Object>::from_handle_map(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_null(this: *mut Self, arg1: Handle<Null>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_null(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_object_object(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (4usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 5] = [
            DirectHandle::<Object>::from_handle(arg1),
            DirectHandle::<Object>::from_handle(args),
            DirectHandle::<Object>::from_handle(args_3),
            DirectHandle::<Object>::from_handle(args_4),
            DirectHandle::<Object>::from_handle(args_5),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_object_object_2(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_handle(arg1),
            DirectHandle::<Object>::from_handle(args),
            DirectHandle::<Object>::from_handle(args_3),
            DirectHandle::<Object>::from_handle(args_4),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_object(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle(arg1), DirectHandle::<Object>::from_handle(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_smi(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle(arg1), DirectHandle::<Object>::from_handle_smi(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object(this: *mut Self, arg1: Handle<Object>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_object(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_smi(arg1), DirectHandle::<Object>::from_handle(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_smi_smi(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
        args_4: Handle<Smi>,
        args_5: Handle<Smi>,
        args_6: Handle<Smi>,
        args_7: Handle<Smi>,
        args_8: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (7usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 8] = [
            DirectHandle::<Object>::from_handle_smi(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            DirectHandle::<Object>::from_handle_smi(args_3),
            DirectHandle::<Object>::from_handle_smi(args_4),
            DirectHandle::<Object>::from_handle_smi(args_5),
            DirectHandle::<Object>::from_handle_smi(args_6),
            DirectHandle::<Object>::from_handle_smi(args_7),
            DirectHandle::<Object>::from_handle_smi(args_8),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_smi_smi_2(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_handle_smi(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            DirectHandle::<Object>::from_handle_smi(args_3),
            DirectHandle::<Object>::from_handle_smi(args_4),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_smi_smi_3(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (2usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_handle_smi(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            DirectHandle::<Object>::from_handle_smi(args_3),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_smi(this: *mut Self, arg1: Handle<Smi>, args: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_smi(arg1), DirectHandle::<Object>::from_handle_smi(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi(this: *mut Self, arg1: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_smi(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string_string(
        this: *mut Self,
        arg1: Handle<String>,
        args: Handle<String>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_string(arg1), DirectHandle::<Object>::from_handle_string(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string(this: *mut Self, arg1: Handle<String>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_string(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_symbol(this: *mut Self, arg1: Handle<Symbol>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_symbol(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_true(this: *mut Self, arg1: Handle<True>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_true(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_undefined(this: *mut Self, arg1: Handle<Undefined>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_undefined(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_number(this: *mut Self, arg1: HandleHeapNumber) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_number(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_checked<T: Copy, U: Copy, T_2: Copy>(
        this: *mut Self,
        args: Handle<T>,
        args_2: Handle<U>,
    ) -> DirectHandle<T_2>
    where
        Self: Call<T, U, Handle<T>, Handle<U>>,
    {
        let result = DirectHandle::<Object>::from_handle(
            <Self as Call<T, U, Handle<T>, Handle<U>>>::call(this, args, args_2).to_handle_checked(),
        );
        cast::<DirectHandle<Object>, DirectHandle<T_2>, T_2, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_smi<T: Copy>(this: *mut Self, args: Handle<Smi>) -> DirectHandle<T> {
        let result = DirectHandle::<Object>::from_handle(Self::call_with_arg1_smi(this, args).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<T>, T, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_object(this: *mut Self, args: Handle<Object>) -> DirectHandle<Smi> {
        let result = DirectHandle::<Object>::from_handle(Self::call_with_arg1_object(this, args).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<Smi>, Smi, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_2(this: *mut Self) -> DirectHandle<Smi> {
        let result = DirectHandle::<Object>::from_handle(Self::call(this).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<Smi>, Smi, Object>(result)
    }

    #[inline]
    pub unsafe fn check_call_with_a_and_b_and_c(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
    ) {
        Self::check_call_with_a_and_b_and_c_and_d(this, expected, a, b, c, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn check_call_with_a_and_b(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
    ) {
        Self::check_call_with_a_and_b_and_c(this, expected, a, b, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn check_call_with_a(this: *mut Self, expected: DirectHandle<Object>, a: Handle<Object>) {
        Self::check_call_with_a_and_b(this, expected, a, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn check_call(this: *mut Self, expected: DirectHandle<Object>) {
        Self::check_call_with_a(this, expected, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn check_true(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        Self::check_call_with_a_and_b(this, DirectHandle::<Object>::from_handle(Self::true_value(this)), a, b);
    }

    #[inline]
    pub unsafe fn check_true_with_c(this: *mut Self, a: Handle<Object>, b: Handle<Object>, c: Handle<Object>) {
        Self::check_call_with_a_and_b_and_c(this, DirectHandle::<Object>::from_handle(Self::true_value(this)), a, b, c);
    }

    #[inline]
    pub unsafe fn check_true_with_c_and_d(
        this: *mut Self,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        Self::check_call_with_a_and_b_and_c_and_d(
            this,
            DirectHandle::<Object>::from_handle(Self::true_value(this)),
            a,
            b,
            c,
            d,
        );
    }

    #[inline]
    pub unsafe fn check_false(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        Self::check_call_with_a_and_b(this, DirectHandle::<Object>::from_handle(Self::false_value(this)), a, b);
    }

    #[inline]
    pub unsafe fn build_function(ret: *mut basic_string<i8>, this: *mut Self, param_count: i32) {
        <basic_string<i8>>::construct_with_s(ret, c"(function(".as_ptr(), rt::zeroed!(allocator<i8>));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            <basic_string<i8>>::add_assign_i8(ret, b'a' as i8);
            for i in 1..param_count {
                <basic_string<i8>>::add_assign_i8(ret, b',' as i8);
                <basic_string<i8>>::add_assign_i8(ret, (b'a' as i32).wrapping_add(i) as i8);
            }
        }
        <basic_string<i8>>::add_assign_2(ret, c"){})".as_ptr());
        core::mem::forget(_function_string);
    }
}

impl rt::Destroy for FunctionTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTester) { FunctionTester::destroy(this) }
}

pub trait Call<T, U, Arg1, Args0>: Sized {
    unsafe fn call(this: *mut FunctionTester, arg1: Arg1, args: Args0) -> MaybeHandle<Object>;
}

impl Call<Object, Object, Handle<Object>, Handle<Object>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Object>, args: Handle<Object>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_object_object(this, arg1, args)
    }
}

impl Call<Object, Smi, Handle<Object>, Handle<Smi>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Object>, args: Handle<Smi>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_object_smi(this, arg1, args)
    }
}

impl Call<Smi, Object, Handle<Smi>, Handle<Object>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Smi>, args: Handle<Object>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_smi_object(this, arg1, args)
    }
}

impl Call<Smi, Smi, Handle<Smi>, Handle<Smi>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Smi>, args: Handle<Smi>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_smi_smi(this, arg1, args)
    }
}

impl FunctionTester {
    pub unsafe fn construct(this: *mut Self, source: *const i8, flags: u32) {
        InitializedHandleScope::construct(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        (*this).function = Self::new_function(this, source);
        (*this).flags = flags;
        Self::compile(this, (*this).function);
        let supported_flags = OptimizedCompilationInfo::INLINING;
        check_eq_2!(0, (*this).flags & !supported_flags, c"0u == flags_ & ~supported_flags");
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn construct_with_code(this: *mut Self, code: DirectHandle<Code>, param_count: i32) {
        InitializedHandleScope::construct(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        (*this).function = {
            rt::temp!(t, basic_string<i8>);
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
            Self::build_function(t.p(), this, param_count);
            Self::new_function(this, <basic_string<i8>>::c_str(t.live()))
        };
        (*this).flags = 0;
        check_le_2!(0, param_count, c"0 <= param_count");
        Self::compile(this, (*this).function);
        JSFunction::update_code(
            (*this).function.arrow().arrow(),
            (*this).isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn check_throws(this: *mut Self, a: Handle<Object>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(Self::call_with_arg1_object(this, a));
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_with_b(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(Self::call_with_arg1_object_object(this, a, b));
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_return_message(this: *mut Self, a: Handle<Object>, b: Handle<Object>) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(Self::call_with_arg1_object_object(this, a, b));
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!TryCatch::message(try_catch).base.base.is_empty(), c"!try_catch.Message().IsEmpty()");
        TryCatch::message(try_catch)
    }

    pub unsafe fn check_call_with_a_and_b_and_c_and_d(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        let result = DirectHandle::<Object>::from_handle(
            Self::call_with_arg1_object_object_object_2(this, a, b, c, d).to_handle_checked(),
        );
        check!(
            Object::same_value(expected.deref_object(), result.deref_object()),
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn new_function(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(Utils::open_handle_function(Local::<
            Function,
        >::deref(
            &Local::<Function>::cast(compile_run_str(source)),
        )))
    }

    pub unsafe fn new_object(this: *mut Self, source: *const i8) -> DirectHandle<JSObject> {
        DirectHandle::from_handle(cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(
            Utils::open_handle_object(Local::<v8_object::Object>::deref(&Local::<v8_object::Object>::cast(
                compile_run_str(source),
            ))),
        ))
    }

    pub unsafe fn val(this: *mut Self, string: *const i8) -> Handle<String> {
        Factory::internalize_utf8_string(
            Isolate::factory((*this).isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(string),
        )
    }

    pub unsafe fn val_f64(this: *mut Self, value: f64) -> Handle<Object> {
        Handle::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            value,
        ))
    }

    pub unsafe fn infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle_heap_number(FactoryBase::<Factory>::infinity_value::<Isolate>(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn minus_infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle(Self::val_f64(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle_heap_number(FactoryBase::<Factory>::nan_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn null(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn true_value(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<True>(FactoryBase::<Factory>::true_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn false_value(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<False>(FactoryBase::<Factory>::false_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn compile(this: *mut Self, f: Handle<JSFunction>) -> Handle<JSFunction> {
        rt::object!(zone = Zone::construct(Isolate::allocator((*this).isolate), c"Compile".as_ptr()));
        optimize(f, zone, (*this).isolate, (*this).flags)
    }
}

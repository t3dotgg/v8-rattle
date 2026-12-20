// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference.cc, src/codegen/external-reference.h
// What libv8.so has in another form than src/codegen/external_reference.rs, or alone.

use super::*;
use crate::src::api::api::{
    invoke_accessor_getter_callback_c, invoke_function_callback_generic_c, invoke_function_callback_optimized_c,
    invoke_named_interceptor_getter_callback_c, invoke_named_interceptor_setter_callback_c,
};
use crate::src::wasm::wasm_js::{
    web_assembly_compile_c, web_assembly_exception_get_arg_c, web_assembly_exception_get_stack_c,
    web_assembly_exception_is_c, web_assembly_global_get_value_c, web_assembly_global_set_value_c,
    web_assembly_global_value_of_c, web_assembly_instance_get_exports_c, web_assembly_instantiate_c,
    web_assembly_memory_get_buffer_c, web_assembly_memory_grow_c, web_assembly_memory_map_descriptor_c,
    web_assembly_memory_map_descriptor_map_c, web_assembly_memory_map_descriptor_unmap_c,
    web_assembly_memory_to_fixed_length_buffer_c, web_assembly_memory_to_resizable_buffer_c,
    web_assembly_module_custom_sections_c, web_assembly_module_exports_c, web_assembly_module_imports_c,
    web_assembly_table_get_c, web_assembly_table_get_length_c, web_assembly_table_grow_c, web_assembly_table_set_c,
    web_assembly_validate_c,
};

pub unsafe extern "C" fn abort_with_sandbox_violation_c() { abort_with_sandbox_violation() }

impl ExternalReference {
    pub unsafe fn wasm_web_assembly_compile() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_compile_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_exception_get_arg() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_get_arg_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_exception_get_stack() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_get_stack_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_exception_is() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_exception_is_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_global_get_value() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_get_value_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_global_set_value() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_set_value_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_global_value_of() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_global_value_of_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_instance_get_exports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_instance_get_exports_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_instantiate() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_instantiate_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_get_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_get_buffer_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_grow() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_grow_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_map_descriptor() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_map_descriptor_map() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_map_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_map_descriptor_unmap() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_map_descriptor_unmap_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_to_fixed_length_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_to_fixed_length_buffer_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_memory_to_resizable_buffer() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_memory_to_resizable_buffer_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_module_custom_sections() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_custom_sections_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_module_exports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_exports_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_module_imports() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_module_imports_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_table_get() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_get_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_table_get_length() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_get_length_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_table_grow() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_grow_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_table_set() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_table_set_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }

    pub unsafe fn wasm_web_assembly_validate() -> Self {
        Self::with_address(rt::fn_address(
            web_assembly_validate_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        ))
    }
}

impl ExternalReference {
    pub unsafe fn abort_with_sandbox_violation() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(abort_with_sandbox_violation_c as unsafe extern "C" fn()),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

impl ExternalReference {
    pub unsafe fn invoke_function_callback_generic() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_function_callback_generic_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        );
        let thunk_type = ExternalReferenceType::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_function_callback_optimized() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_function_callback_optimized_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>),
        );
        let thunk_type = ExternalReferenceType::DIRECT_API_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_accessor_getter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_accessor_getter_callback_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
        );
        let thunk_type = ExternalReferenceType::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_named_interceptor_getter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_named_interceptor_getter_callback_c
                as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        );
        let thunk_type = ExternalReferenceType::DIRECT_GETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(&raw mut thunk_fun, thunk_type)
    }

    pub unsafe fn invoke_named_interceptor_setter_callback() -> Self {
        let thunk_address: usize = rt::fn_address(
            invoke_named_interceptor_setter_callback_c
                as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        );
        let thunk_type = ExternalReferenceType::DIRECT_SETTER_CALL;
        let mut thunk_fun = ApiFunction::new(thunk_address);
        Self::create_api_function(&raw mut thunk_fun, thunk_type)
    }
}

pub unsafe extern "C" fn invalidate_prototype_chains_wrapper_c(p0: usize) -> usize {
    invalidate_prototype_chains_wrapper(p0)
}

impl ExternalReference {
    pub unsafe fn invalidate_prototype_chains_function() -> Self {
        Self::with_address(Self::redirect(
            rt::fn_address(invalidate_prototype_chains_wrapper_c as unsafe extern "C" fn(usize) -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ))
    }
}

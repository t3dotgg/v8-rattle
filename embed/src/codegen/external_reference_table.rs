// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference-table.cc, src/codegen/external-reference-table.h
// What libv8.so has in another form than src/codegen/external_reference_table.rs, or alone.

use super::*;

pub static ADD_ACCESSORS_ACCESSORS: rt::ConstWords<[usize; 20], 20> = rt::ConstWords::new([
    rt::word(Accessors::arguments_iterator_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(Accessors::array_length_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(
        Accessors::bound_function_length_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(
        Accessors::bound_function_name_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(Accessors::function_name_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(Accessors::function_length_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(Accessors::function_prototype_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(
        Accessors::module_namespace_entry_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(Accessors::string_length_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(Accessors::value_unavailable_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>)),
    rt::word(
        Accessors::wrapped_function_length_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(
        Accessors::wrapped_function_name_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(
        Accessors::instantiate_lazy_closure_getter_c as unsafe extern "C" fn(usize, *const PropertyCallbackInfo<Value>),
    ),
    rt::word(
        Accessors::array_length_setter_c as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>),
    ),
    rt::word(
        Accessors::function_prototype_setter_c
            as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>),
    ),
    rt::word(
        Accessors::module_namespace_entry_setter_c
            as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>),
    ),
    rt::word(
        Accessors::reconfigure_to_data_property_c
            as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>),
    ),
    rt::word(
        Accessors::value_unavailable_setter_c
            as unsafe extern "C" fn(usize, usize, *const PropertyCallbackInfo<Boolean>),
    ),
    rt::word(Accessors::error_stack_getter_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)),
    rt::word(Accessors::error_stack_setter_c as unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)),
]);

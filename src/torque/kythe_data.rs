// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/kythe-data.cc, src/torque/kythe-data.h

use crate::lib::__hash_table::{
    __hash_const_iterator, __hash_iterator, __hash_node_0053, __hash_node_0f90, __hash_node_30c1, __hash_node_3120,
    __hash_node_9506,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_Callable_ptr_usize,
    unordered_map_const_Declarable_ptr_usize, unordered_map_const_Field_ptr_5242, unordered_map_const_Field_ptr_usize,
    unordered_map_const_Value_ptr_usize, unordered_map_usize_usize,
};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::declarable::{Callable, Declarable, Declarable_vtable, Value};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::Field;

pub unsafe fn MakeKythePosition(ret: *mut KythePosition, pos: *const SourcePosition) {
    KythePosition::ctor(ret);
    let _p = rt::guard(ret);
    if (*pos).source.IsValid() {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*ret).file_path,
            SourceFileMap::PathFromV8Root((*pos).source),
        );
    } else {
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ret).file_path, c"UNKNOWN".as_ptr());
    }
    (*ret).start_offset = (*pos).start.offset as usize;
    (*ret).end_offset = (*pos).end.offset as usize;
    core::mem::forget(_p);
}

impl KytheData {
    /// Constants
    pub unsafe fn AddConstantDefinition(constant: *const Value) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        // Check if we know the constant already.
        let it: __hash_map_iterator<__hash_iterator<*mut __hash_node_0f90>> =
            unordered_map_const_Value_ptr_usize::__Cr_find_T_57c8f(&raw mut (*that).constants_, &raw const constant);
        if !__Cr_op_eq_T_T_95895::<*const Value, usize>(
            it,
            unordered_map_const_Value_ptr_usize::end(&raw mut (*that).constants_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this constant.
        rt::local!(pos, KythePosition);
        MakeKythePosition(pos, &raw const (*Value::name(constant)).base.pos);
        let _pos = rt::guard(pos);
        let constant_id: usize = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Constant,
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*Value::name(constant)).value);
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Value_ptr_usize::insert_T_T_1085(
            &raw mut (*that).constants_,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0f90>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<*const Value, usize>(constant, constant_id),
        );
        constant_id
    }

    pub unsafe fn AddConstantUse(use_position: SourcePosition, constant: *const Value) {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        let constant_id: usize = Self::AddConstantDefinition(constant);
        rt::local!(use_pos, KythePosition);
        MakeKythePosition(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Constant,
                constant_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), use_pos);
                    t_1.live()
                },
            );
        }
    }

    /// Callables
    pub unsafe fn AddFunctionDefinition(callable: *mut Callable) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        // Check if we know the caller already.
        let it: __hash_map_iterator<__hash_iterator<*mut __hash_node_30c1>> =
            unordered_map_Callable_ptr_usize::find_Callable_ptr_ref(&raw mut (*that).callables_, &raw const callable);
        if !__Cr_op_eq_T_T_95895::<*mut Callable, usize>(
            it,
            unordered_map_Callable_ptr_usize::end(&raw mut (*that).callables_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this callable.
        let ident_pos: SourcePosition = Declarable::IdentifierPosition(callable as *const Declarable);
        let callable_id: usize = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            rt::temp!(t_3, basic_string<i8>);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition_2)(
                (*that).consumer_,
                kythe_consumer_kind::Function,
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), Callable::ExternalName(callable));
                    t_1.live()
                },
                {
                    MakeKythePosition(t_2.p(), &raw const ident_pos);
                    t_2.live()
                },
                Callable::IsExternal(callable),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), Callable::ReadableName(callable));
                    t_3.live()
                },
            )
        };
        unordered_map_Callable_ptr_usize::insert_pair_Callable_ptr_usize_0___hash_map_const_iterator_5b8c(
            &raw mut (*that).callables_,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_30c1>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<*mut Callable, usize>(callable, callable_id),
        );
        callable_id
    }

    pub unsafe fn AddCall(caller: *mut Callable, call_position: SourcePosition, callee: *mut Callable) {
        if caller.is_null() {
            // Ignore those for now.
            return;
        }
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        if call_position.source.IsValid() {
            let caller_id: usize = Self::AddFunctionDefinition(caller);
            let callee_id: usize = Self::AddFunctionDefinition(callee);
            rt::local!(call_pos, KythePosition);
            MakeKythePosition(call_pos, &raw const call_position);
            let _call_pos = rt::guard(call_pos);
            {
                rt::temp!(t_1, KythePosition);
                ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddCall)(
                    (*that).consumer_,
                    kythe_consumer_kind::Function,
                    caller_id,
                    {
                        KythePosition::ctor_KythePosition_ref(t_1.p(), call_pos);
                        t_1.live()
                    },
                    callee_id,
                );
            }
        }
    }

    /// Class fields
    pub unsafe fn AddClassFieldDefinition(field: *const Field) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        // Check if we know that field already.
        let it: __hash_map_iterator<__hash_iterator<*mut __hash_node_0053>> =
            unordered_map_const_Field_ptr_usize::__Cr_find_T_57c8f(&raw mut (*that).class_fields_, &raw const field);
        if !__Cr_op_eq_T_T_95895::<*const Field, usize>(
            it,
            unordered_map_const_Field_ptr_usize::end(&raw mut (*that).class_fields_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this field.
        rt::local!(pos, KythePosition);
        MakeKythePosition(pos, &raw const (*field).pos);
        let _pos = rt::guard(pos);
        let field_id: usize = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::ClassField,
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*field).name_and_type.name);
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Field_ptr_usize::insert_T_T_1085(
            &raw mut (*that).class_fields_,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0053>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<*const Field, usize>(field, field_id),
        );
        field_id
    }

    pub unsafe fn AddClassFieldUse(use_position: SourcePosition, field: *const Field) {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        let field_id: usize = Self::AddClassFieldDefinition(field);
        rt::local!(use_pos, KythePosition);
        MakeKythePosition(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::ClassField,
                field_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), use_pos);
                    t_1.live()
                },
            );
        }
    }

    /// Bindings
    pub unsafe fn AddBindingDefinition_Binding_LocalValue_ptr(binding: *mut Binding<LocalValue>) -> usize {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let binding_index: usize = Binding::<LocalValue>::unique_index(binding);
        Self::AddBindingDefinitionImpl(
            binding_index,
            Binding::<LocalValue>::name(binding),
            &Binding::<LocalValue>::declaration_position(binding),
        )
    }

    pub unsafe fn AddBindingDefinition(binding: *mut Binding<LocalLabel>) -> usize {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let binding_index: usize = Binding::<LocalLabel>::unique_index(binding);
        Self::AddBindingDefinitionImpl(
            binding_index,
            Binding::<LocalLabel>::name(binding),
            &Binding::<LocalLabel>::declaration_position(binding),
        )
    }

    pub unsafe fn AddBindingDefinitionImpl(
        binding_index: usize,
        name: *const basic_string<i8>,
        ident_pos: *const SourcePosition,
    ) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        // Check if we know the binding already.
        let it: __hash_map_iterator<__hash_iterator<*mut __hash_node_9506>> =
            unordered_map_usize_usize::__Cr_find_usize_ref_7f858(
                &raw mut (*that).local_bindings_,
                &raw const binding_index,
            );
        if !__Cr_op_eq_T_T_95895::<usize, usize>(it, unordered_map_usize_usize::end(&raw mut (*that).local_bindings_)) {
            return (*it.op_arrow()).second;
        }
        // Register this binding.
        let binding_id: usize = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), name);
                    t_1.live()
                },
                {
                    MakeKythePosition(t_2.p(), ident_pos);
                    t_2.live()
                },
            )
        };
        unordered_map_usize_usize::insert_pair_usize_usize_0___hash_map_const_iterator_1177(
            &raw mut (*that).local_bindings_,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_9506>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<usize, usize>(binding_index, binding_id),
        );
        binding_id
    }

    pub unsafe fn AddBindingUse_Binding_LocalValue_ptr(
        use_position: SourcePosition,
        binding: *mut Binding<LocalValue>,
    ) {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        let binding_id: usize = Self::AddBindingDefinition_Binding_LocalValue_ptr(binding);
        rt::local!(use_pos, KythePosition);
        MakeKythePosition(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                binding_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), use_pos);
                    t_1.live()
                },
            );
        }
    }

    pub unsafe fn AddBindingUse(use_position: SourcePosition, binding: *mut Binding<LocalLabel>) {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        let binding_id: usize = Self::AddBindingDefinition(binding);
        rt::local!(use_pos, KythePosition);
        MakeKythePosition(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                binding_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), use_pos);
                    t_1.live()
                },
            );
        }
    }

    /// Types
    pub unsafe fn AddTypeDefinition(type_decl: *const Declarable) -> usize {
        rt::check!(!type_decl.is_null(), V8_Fatal, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        // Check if we know that type already.
        let it: __hash_map_iterator<__hash_iterator<*mut __hash_node_3120>> =
            unordered_map_const_Declarable_ptr_usize::__Cr_find_T_57c8f(&raw mut (*that).types_, &raw const type_decl);
        if !__Cr_op_eq_T_T_95895::<*const Declarable, usize>(
            it,
            unordered_map_const_Declarable_ptr_usize::end(&raw mut (*that).types_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this type.
        rt::local!(pos, KythePosition);
        MakeKythePosition(pos, &Declarable::IdentifierPosition(type_decl));
        let _pos = rt::guard(pos);
        let type_id: usize = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Type,
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        ((**(type_decl as *const *const Declarable_vtable)).type_name)(type_decl),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Declarable_ptr_usize::insert_T_T_1085(
            &raw mut (*that).types_,
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_3120>>::__Cr_new_T_f60d3(it),
            &mut __Cr_make_pair_T_T_525_9be21::<*const Declarable, usize>(type_decl, type_id),
        );
        type_id
    }

    pub unsafe fn AddTypeUse(use_position: SourcePosition, type_decl: *const Declarable) {
        rt::check!(!type_decl.is_null(), V8_Fatal, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::base_Get_ec5f1();
        let type_id: usize = Self::AddTypeDefinition(type_decl);
        rt::local!(use_pos, KythePosition);
        MakeKythePosition(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Type,
                type_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), use_pos);
                    t_1.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KythePosition {
    pub file_path: basic_string<i8>,
    pub start_offset: usize,
    pub end_offset: usize,
}

impl rt::Destroy for KythePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut KythePosition) { KythePosition::dtor(this) }
}

impl KythePosition {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).file_path); }

    #[inline]
    pub unsafe fn ctor_KythePosition_ref(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).file_path, &raw const (*p1).file_path);
        (*this).start_offset = (*p1).start_offset;
        (*this).end_offset = (*p1).end_offset;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).file_path); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumer_vtable {
    pub destroy: unsafe fn(*mut KytheConsumer),
    pub delete: unsafe fn(*mut KytheConsumer),
    pub AddDefinition:
        unsafe fn(*mut KytheConsumer, KytheConsumer_Kind, *mut basic_string<i8>, *mut KythePosition) -> usize,
    pub AddDefinition_2: unsafe fn(
        *mut KytheConsumer,
        KytheConsumer_Kind,
        *mut basic_string<i8>,
        *mut KythePosition,
        bool,
        *mut basic_string<i8>,
    ) -> usize,
    pub AddUse: unsafe fn(*mut KytheConsumer, KytheConsumer_Kind, usize, *mut KythePosition),
    pub AddCall: unsafe fn(*mut KytheConsumer, KytheConsumer_Kind, usize, *mut KythePosition, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumer {
    pub vptr: *const rt::Table,
}

pub type KytheConsumer_Kind = i32;
pub mod kythe_consumer_kind {
    pub const Unspecified: i32 = 0;
    pub const Constant: i32 = 1;
    pub const Function: i32 = 2;
    pub const ClassField: i32 = 3;
    pub const Variable: i32 = 4;
    pub const Type: i32 = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheData {
    pub consumer_: *mut KytheConsumer,
    pub constants_: unordered_map_const_Value_ptr_usize,
    pub callables_: unordered_map_Callable_ptr_usize,
    pub field_uses_: unordered_map_const_Field_ptr_5242,
    pub local_bindings_: unordered_map_usize_usize,
    pub types_: unordered_map_const_Declarable_ptr_usize,
    pub class_fields_: unordered_map_const_Field_ptr_usize,
}

impl rt::Destroy for KytheData {
    #[inline(always)]
    unsafe fn destroy(this: *mut KytheData) { KytheData::dtor(this) }
}

impl KytheData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_const_Field_ptr_usize::__Cr_dtor_a89c1(&raw mut (*this).class_fields_);
        unordered_map_const_Declarable_ptr_usize::__Cr_dtor_a89c1(&raw mut (*this).types_);
        unordered_map_usize_usize::__Cr_dtor_a89c1(&raw mut (*this).local_bindings_);
        unordered_map_const_Field_ptr_5242::__Cr_dtor_d4ffb(&raw mut (*this).field_uses_);
        unordered_map_Callable_ptr_usize::__Cr_dtor_a89c1(&raw mut (*this).callables_);
        unordered_map_const_Value_ptr_usize::__Cr_dtor_a89c1(&raw mut (*this).constants_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).constants_ = unordered_map_const_Value_ptr_usize::new();
        (*this).callables_ = unordered_map_Callable_ptr_usize::new();
        (*this).field_uses_ = unordered_map_const_Field_ptr_5242::new();
        (*this).local_bindings_ = unordered_map_usize_usize::new();
        (*this).types_ = unordered_map_const_Declarable_ptr_usize::new();
        (*this).class_fields_ = unordered_map_const_Field_ptr_usize::new();
    }

    #[inline]
    pub unsafe fn SetConsumer(consumer: *mut KytheConsumer) {
        (*ContextualVariable::<Self, Self>::base_Get_ec5f1()).consumer_ = consumer;
    }
}

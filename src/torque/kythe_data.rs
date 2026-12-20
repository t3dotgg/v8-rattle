// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/kythe-data.cc, src/torque/kythe-data.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::unordered_map::{__hash_map_const_iterator_1177, unordered_map_usize_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__utility::pair::{
    make_pair_Callable_ptr_ref_usize_ref, make_pair_Declarable_ptr_ref_usize_ref, make_pair_Field_ptr_ref_usize_ref,
    make_pair_Value_ptr_ref_usize_ref, make_pair_usize_ref_usize_ref,
};
use crate::src::torque::copies::lib::unordered_map::{
    __hash_map_const_iterator_170e, __hash_map_const_iterator_438d, __hash_map_const_iterator_5b8c,
    __hash_map_const_iterator_eb97, op_eq, op_eq___hash_map_iterator_6810_ref, op_eq___hash_map_iterator_6826_ref,
    op_eq___hash_map_iterator_7da3_ref, op_eq___hash_map_iterator_ec17_ref, unordered_map_Callable_ptr_usize,
    unordered_map_const_Declarable_ptr_usize, unordered_map_const_Field_ptr_5242, unordered_map_const_Field_ptr_usize,
    unordered_map_const_Value_ptr_usize,
};
use crate::src::torque::copies::src::base::contextual::ContextualVariable_KytheData_KytheData;
use crate::src::torque::declarable::{Callable, Declarable, Declarable_vtable, Value};
use crate::src::torque::implementation_visitor::{Binding_LocalLabel, Binding_LocalValue};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::Field;

pub unsafe fn MakeKythePosition(ret: *mut KythePosition, pos: *const SourcePosition) {
    KythePosition::ctor(ret);
    let _p = rt::guard(ret);
    if (*pos).source.IsValid() {
        string::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*ret).file_path,
            SourceFileMap::PathFromV8Root((*pos).source),
        );
    } else {
        string::op_assign_i8_ptr(&raw mut (*ret).file_path, c"UNKNOWN".as_ptr());
    }
    (*ret).start_offset = (*pos).start.offset as usize;
    (*ret).end_offset = (*pos).end.offset as usize;
    _p.forget();
}

impl KytheData {
    // Constants
    pub unsafe fn AddConstantDefinition(constant: *const Value) -> usize {
        let that = ContextualVariable_KytheData_KytheData::Get();
        // Check if we know the constant already.
        let it = unordered_map_const_Value_ptr_usize::find(&raw mut (*that).constants_, &raw const constant);
        if !op_eq___hash_map_iterator_ec17_ref(
            it,
            unordered_map_const_Value_ptr_usize::end(&raw mut (*that).constants_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this constant.
        let mut pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut pos, &raw const (*Value::name(constant)).base.pos);
        let _pos = rt::guard(&raw mut pos);
        let constant_id: usize = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Constant,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*Value::name(constant)).value);
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), &raw const pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Value_ptr_usize::insert_pair_const_Value_ptr_usize_0___hash_map_const_iterator_170e(
            &raw mut (*that).constants_,
            __hash_map_const_iterator_170e::new(it),
            &mut make_pair_Value_ptr_ref_usize_ref(constant, constant_id),
        );
        constant_id
    }

    pub unsafe fn AddConstantUse(use_position: SourcePosition, constant: *const Value) {
        let that = ContextualVariable_KytheData_KytheData::Get();
        let constant_id = Self::AddConstantDefinition(constant);
        let mut use_pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut use_pos, &raw const use_position);
        let _use_pos = rt::guard(&raw mut use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Constant,
                constant_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const use_pos);
                    t_1.live()
                },
            );
        }
    }

    // Callables
    pub unsafe fn AddFunctionDefinition(callable: *mut Callable) -> usize {
        let that = ContextualVariable_KytheData_KytheData::Get();
        // Check if we know the caller already.
        let it = unordered_map_Callable_ptr_usize::find(&raw mut (*that).callables_, &raw const callable);
        if !op_eq(it, unordered_map_Callable_ptr_usize::end(&raw mut (*that).callables_)) {
            return (*it.op_arrow()).second;
        }
        // Register this callable.
        let ident_pos = Declarable::IdentifierPosition(callable as *const Declarable);
        let callable_id: usize = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, KythePosition);
            rt::temp!(t_3, string);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition_2)(
                (*that).consumer_,
                kythe_consumer_kind::Function,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), Callable::ExternalName(callable));
                    t_1.live()
                },
                {
                    MakeKythePosition(t_2.p(), &raw const ident_pos);
                    t_2.live()
                },
                Callable::IsExternal(callable),
                {
                    string::__Cr_ctor_string_ref_366d5(t_3.p(), Callable::ReadableName(callable));
                    t_3.live()
                },
            )
        };
        unordered_map_Callable_ptr_usize::insert_pair_Callable_ptr_usize_0___hash_map_const_iterator_5b8c(
            &raw mut (*that).callables_,
            __hash_map_const_iterator_5b8c::new(it),
            &mut make_pair_Callable_ptr_ref_usize_ref(callable, callable_id),
        );
        callable_id
    }

    pub unsafe fn AddCall(caller: *mut Callable, call_position: SourcePosition, callee: *mut Callable) {
        if caller.is_null() {
            return;
        }
        let that = ContextualVariable_KytheData_KytheData::Get();
        if call_position.source.IsValid() {
            let caller_id = Self::AddFunctionDefinition(caller);
            let callee_id = Self::AddFunctionDefinition(callee);
            let mut call_pos = rt::room!(KythePosition);
            MakeKythePosition(&raw mut call_pos, &raw const call_position);
            let _call_pos = rt::guard(&raw mut call_pos);
            {
                rt::temp!(t_1, KythePosition);
                ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddCall)(
                    (*that).consumer_,
                    kythe_consumer_kind::Function,
                    caller_id,
                    {
                        KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const call_pos);
                        t_1.live()
                    },
                    callee_id,
                );
            }
        }
    }

    // Class fields
    pub unsafe fn AddClassFieldDefinition(field: *const Field) -> usize {
        let that = ContextualVariable_KytheData_KytheData::Get();
        // Check if we know that field already.
        let it = unordered_map_const_Field_ptr_usize::find(&raw mut (*that).class_fields_, &raw const field);
        if !op_eq___hash_map_iterator_7da3_ref(
            it,
            unordered_map_const_Field_ptr_usize::end(&raw mut (*that).class_fields_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this field.
        let mut pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut pos, &raw const (*field).pos);
        let _pos = rt::guard(&raw mut pos);
        let field_id: usize = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::ClassField,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const (*field).name_and_type.name);
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), &raw const pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Field_ptr_usize::insert_pair_const_Field_ptr_usize_0___hash_map_const_iterator_438d(
            &raw mut (*that).class_fields_,
            __hash_map_const_iterator_438d::new(it),
            &mut make_pair_Field_ptr_ref_usize_ref(field, field_id),
        );
        field_id
    }

    pub unsafe fn AddClassFieldUse(use_position: SourcePosition, field: *const Field) {
        let that = ContextualVariable_KytheData_KytheData::Get();
        let field_id = Self::AddClassFieldDefinition(field);
        let mut use_pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut use_pos, &raw const use_position);
        let _use_pos = rt::guard(&raw mut use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::ClassField,
                field_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const use_pos);
                    t_1.live()
                },
            );
        }
    }

    // Bindings
    pub unsafe fn AddBindingDefinition_Binding_LocalValue_ptr(binding: *mut Binding_LocalValue) -> usize {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let binding_index = Binding_LocalValue::unique_index(binding);
        Self::AddBindingDefinitionImpl(
            binding_index,
            Binding_LocalValue::name(binding),
            &Binding_LocalValue::declaration_position(binding),
        )
    }

    pub unsafe fn AddBindingDefinition(binding: *mut Binding_LocalLabel) -> usize {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let binding_index = Binding_LocalLabel::unique_index(binding);
        Self::AddBindingDefinitionImpl(
            binding_index,
            Binding_LocalLabel::name(binding),
            &Binding_LocalLabel::declaration_position(binding),
        )
    }

    pub unsafe fn AddBindingDefinitionImpl(
        binding_index: usize,
        name: *const string,
        ident_pos: *const SourcePosition,
    ) -> usize {
        let that = ContextualVariable_KytheData_KytheData::Get();
        // Check if we know the binding already.
        let it = unordered_map_usize_usize::__Cr_find_usize_ref_7f858(
            &raw mut (*that).local_bindings_,
            &raw const binding_index,
        );
        if !op_eq___hash_map_iterator_6810_ref(
            it,
            unordered_map_usize_usize::__Cr_end_15a65(&raw mut (*that).local_bindings_),
        ) {
            return (*it.__Cr_op_arrow_const_1a086()).second;
        }
        // Register this binding.
        let binding_id: usize = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                {
                    string::__Cr_ctor_string_ref_366d5(t_1.p(), name);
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
            __hash_map_const_iterator_1177::new(it),
            &mut make_pair_usize_ref_usize_ref(binding_index, binding_id),
        );
        binding_id
    }

    pub unsafe fn AddBindingUse_Binding_LocalValue_ptr(use_position: SourcePosition, binding: *mut Binding_LocalValue) {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let that = ContextualVariable_KytheData_KytheData::Get();
        let binding_id = Self::AddBindingDefinition_Binding_LocalValue_ptr(binding);
        let mut use_pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut use_pos, &raw const use_position);
        let _use_pos = rt::guard(&raw mut use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                binding_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const use_pos);
                    t_1.live()
                },
            );
        }
    }

    pub unsafe fn AddBindingUse(use_position: SourcePosition, binding: *mut Binding_LocalLabel) {
        rt::check!(!binding.is_null(), V8_Fatal, c"binding");
        let that = ContextualVariable_KytheData_KytheData::Get();
        let binding_id = Self::AddBindingDefinition(binding);
        let mut use_pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut use_pos, &raw const use_position);
        let _use_pos = rt::guard(&raw mut use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Variable,
                binding_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const use_pos);
                    t_1.live()
                },
            );
        }
    }

    // Types
    pub unsafe fn AddTypeDefinition(type_decl: *const Declarable) -> usize {
        rt::check!(!type_decl.is_null(), V8_Fatal, c"type_decl");
        let that = ContextualVariable_KytheData_KytheData::Get();
        // Check if we know that type already.
        let it = unordered_map_const_Declarable_ptr_usize::find(&raw mut (*that).types_, &raw const type_decl);
        if !op_eq___hash_map_iterator_6826_ref(
            it,
            unordered_map_const_Declarable_ptr_usize::end(&raw mut (*that).types_),
        ) {
            return (*it.op_arrow()).second;
        }
        // Register this type.
        let mut pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut pos, &Declarable::IdentifierPosition(type_decl));
        let _pos = rt::guard(&raw mut pos);
        let type_id: usize = {
            rt::temp!(t_1, string);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddDefinition)(
                (*that).consumer_,
                kythe_consumer_kind::Type,
                {
                    string::ctor_0(
                        t_1.p(),
                        ((**(type_decl as *const *const Declarable_vtable)).type_name)(type_decl),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                },
                {
                    KythePosition::ctor_KythePosition_ref(t_2.p(), &raw const pos);
                    t_2.live()
                },
            )
        };
        unordered_map_const_Declarable_ptr_usize::insert_7a18(
            &raw mut (*that).types_,
            __hash_map_const_iterator_eb97::new(it),
            &mut make_pair_Declarable_ptr_ref_usize_ref(type_decl, type_id),
        );
        type_id
    }

    pub unsafe fn AddTypeUse(use_position: SourcePosition, type_decl: *const Declarable) {
        rt::check!(!type_decl.is_null(), V8_Fatal, c"type_decl");
        let that = ContextualVariable_KytheData_KytheData::Get();
        let type_id = Self::AddTypeDefinition(type_decl);
        let mut use_pos = rt::room!(KythePosition);
        MakeKythePosition(&raw mut use_pos, &raw const use_position);
        let _use_pos = rt::guard(&raw mut use_pos);
        {
            rt::temp!(t_1, KythePosition);
            ((**((*that).consumer_ as *const *const KytheConsumer_vtable)).AddUse)(
                (*that).consumer_,
                kythe_consumer_kind::Type,
                type_id,
                {
                    KythePosition::ctor_KythePosition_ref(t_1.p(), &raw const use_pos);
                    t_1.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KythePosition {
    pub file_path: string,
    pub start_offset: usize,
    pub end_offset: usize,
}

impl rt::Destroy for KythePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut KythePosition) { KythePosition::dtor(this) }
}

impl KythePosition {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { string::ctor(&raw mut (*this).file_path); }

    #[inline]
    pub unsafe fn ctor_KythePosition_ref(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).file_path, &raw const (*p1).file_path);
        (*this).start_offset = (*p1).start_offset;
        (*this).end_offset = (*p1).end_offset;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).file_path); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumer_vtable {
    pub destroy: unsafe fn(*mut KytheConsumer),
    pub delete: unsafe fn(*mut KytheConsumer),
    pub AddDefinition: unsafe fn(*mut KytheConsumer, KytheConsumer_Kind, *mut string, *mut KythePosition) -> usize,
    pub AddDefinition_2:
        unsafe fn(*mut KytheConsumer, KytheConsumer_Kind, *mut string, *mut KythePosition, bool, *mut string) -> usize,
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
        unordered_map_const_Field_ptr_usize::dtor(&raw mut (*this).class_fields_);
        unordered_map_const_Declarable_ptr_usize::dtor(&raw mut (*this).types_);
        unordered_map_usize_usize::__Cr_dtor_d93fe(&raw mut (*this).local_bindings_);
        unordered_map_const_Field_ptr_5242::dtor(&raw mut (*this).field_uses_);
        unordered_map_Callable_ptr_usize::dtor(&raw mut (*this).callables_);
        unordered_map_const_Value_ptr_usize::dtor(&raw mut (*this).constants_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).constants_ = unordered_map_const_Value_ptr_usize::new();
        (*this).callables_ = unordered_map_Callable_ptr_usize::new();
        (*this).field_uses_ = unordered_map_const_Field_ptr_5242::new();
        (*this).local_bindings_ = unordered_map_usize_usize::__Cr_new_a1439();
        (*this).types_ = unordered_map_const_Declarable_ptr_usize::new();
        (*this).class_fields_ = unordered_map_const_Field_ptr_usize::new();
    }

    #[inline]
    pub unsafe fn SetConsumer(consumer: *mut KytheConsumer) {
        (*ContextualVariable_KytheData_KytheData::Get()).consumer_ = consumer;
    }
}

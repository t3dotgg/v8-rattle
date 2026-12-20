// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/kythe-data.cc, src/torque/kythe-data.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::hash_table::{
    HashNodeUsizeCallable, HashNodeUsizeDeclarable, HashNodeUsizeField, HashNodeUsizeUsize, HashNodeUsizeValue,
    __hash_const_iterator, __hash_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    UnorderedMapSourcePosition, UnorderedMapUsizeCallable, UnorderedMapUsizeDeclarable, UnorderedMapUsizeField,
    UnorderedMapUsizeUsize, UnorderedMapUsizeValue, __hash_map_const_iterator, __hash_map_iterator, eq,
};
use crate::lib::utility::make_pair;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::check_2;
use crate::src::torque::ast::Construct;
use crate::src::torque::declarable::{Callable, Declarable, DeclarableVtable, Value};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::Field;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KythePosition {
    pub file_path: basic_string<i8>,
    pub start_offset: usize,
    pub end_offset: usize,
}

impl KythePosition {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).file_path); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).file_path, &raw const (*p1).file_path);
        (*this).start_offset = (*p1).start_offset;
        (*this).end_offset = (*p1).end_offset;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).file_path); }
}

impl rt::Destroy for KythePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut KythePosition) { KythePosition::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumer {
    pub vptr: *const rt::Table,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KytheConsumerKind {
    Unspecified,
    Constant,
    Function,
    ClassField,
    Variable,
    Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumerVtable {
    pub destroy: unsafe fn(*mut KytheConsumer),
    pub delete: unsafe fn(*mut KytheConsumer),
    pub add_definition: unsafe fn(*mut KytheConsumer, i32, *mut basic_string<i8>, *mut KythePosition) -> usize,
    pub add_definition_2: unsafe fn(
        *mut KytheConsumer,
        i32,
        *mut basic_string<i8>,
        *mut KythePosition,
        bool,
        *mut basic_string<i8>,
    ) -> usize,
    pub add_use: unsafe fn(*mut KytheConsumer, i32, usize, *mut KythePosition),
    pub add_call: unsafe fn(*mut KytheConsumer, i32, usize, *mut KythePosition, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheData {
    pub consumer: *mut KytheConsumer,
    pub constants: UnorderedMapUsizeValue,
    pub callables: UnorderedMapUsizeCallable,
    pub field_uses: UnorderedMapSourcePosition,
    pub local_bindings: UnorderedMapUsizeUsize,
    pub types: UnorderedMapUsizeDeclarable,
    pub class_fields: UnorderedMapUsizeField,
}

impl KytheData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapUsizeField::destroy_3(&raw mut (*this).class_fields);
        UnorderedMapUsizeDeclarable::destroy_3(&raw mut (*this).types);
        UnorderedMapUsizeUsize::destroy_3(&raw mut (*this).local_bindings);
        UnorderedMapSourcePosition::destroy_source_position(&raw mut (*this).field_uses);
        UnorderedMapUsizeCallable::destroy_3(&raw mut (*this).callables);
        UnorderedMapUsizeValue::destroy_3(&raw mut (*this).constants);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for KytheData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { KytheData::destroy(this) }
}

impl KytheData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).constants = UnorderedMapUsizeValue::new();
        (*this).callables = UnorderedMapUsizeCallable::new();
        (*this).field_uses = UnorderedMapSourcePosition::new();
        (*this).local_bindings = UnorderedMapUsizeUsize::new();
        (*this).types = UnorderedMapUsizeDeclarable::new();
        (*this).class_fields = UnorderedMapUsizeField::new();
    }

    #[inline]
    pub unsafe fn set_consumer(consumer: *mut KytheConsumer) {
        (*ContextualVariable::<Self, Self>::get()).consumer = consumer;
    }
}

impl rt::Destroy for KytheData {
    #[inline(always)]
    unsafe fn destroy(this: *mut KytheData) { KytheData::destroy(this) }
}

impl Construct for KytheData {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { KytheData::construct(this) }
}

pub unsafe fn make_kythe_position(ret: *mut KythePosition, pos: *const SourcePosition) {
    KythePosition::construct(ret);
    let _p = rt::guard(ret);
    if (*pos).source.is_valid() {
        <basic_string<i8>>::assign_str_str_2(
            &raw mut (*ret).file_path,
            SourceFileMap::path_from_v8_root((*pos).source),
        );
    } else {
        <basic_string<i8>>::assign_str_2(&raw mut (*ret).file_path, c"UNKNOWN".as_ptr());
    }
    (*ret).start_offset = (*pos).start.offset as usize;
    (*ret).end_offset = (*pos).end.offset as usize;
    core::mem::forget(_p);
}

impl KytheData {
    /// Constants
    pub unsafe fn add_constant_definition(constant: *const Value) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the constant already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeValue>> =
            UnorderedMapUsizeValue::find_ptr_2(&raw mut (*that).constants, &raw const constant);
        if !eq::<*const Value, usize>(it, UnorderedMapUsizeValue::end(&raw mut (*that).constants)) {
            return (*it.arrow()).second;
        }
        // Register this constant.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &raw const (*Value::name(constant)).base.pos);
        let _pos = rt::guard(pos);
        let constant_id: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_definition)(
                (*that).consumer,
                KytheConsumerKind::Constant as i32,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*Value::name(constant)).value);
                    t.live()
                },
                {
                    KythePosition::construct_copy(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        UnorderedMapUsizeValue::insert_hash_value_type_2(&raw mut (*that).constants, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeValue>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<*const Value, usize>(constant, constant_id));
        constant_id
    }

    pub unsafe fn add_constant_use(use_position: SourcePosition, constant: *const Value) {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let constant_id: usize = Self::add_constant_definition(constant);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_use)(
                (*that).consumer,
                KytheConsumerKind::Constant as i32,
                constant_id,
                {
                    KythePosition::construct_copy(t.p(), use_pos);
                    t.live()
                },
            );
        }
    }

    /// Callables
    pub unsafe fn add_function_definition(callable: *mut Callable) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the caller already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>> =
            UnorderedMapUsizeCallable::find_callable(&raw mut (*that).callables, &raw const callable);
        if !eq::<*mut Callable, usize>(it, UnorderedMapUsizeCallable::end(&raw mut (*that).callables)) {
            return (*it.arrow()).second;
        }
        // Register this callable.
        let ident_pos: SourcePosition = Declarable::identifier_position(callable as *const Declarable);
        let callable_id: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            rt::temp!(t_3, basic_string<i8>);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_definition_2)(
                (*that).consumer,
                KytheConsumerKind::Function as i32,
                {
                    <basic_string<i8>>::construct_copy(t.p(), Callable::external_name(callable));
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), &raw const ident_pos);
                    t_2.live()
                },
                Callable::is_external(callable),
                {
                    <basic_string<i8>>::construct_copy(t_3.p(), Callable::readable_name(callable));
                    t_3.live()
                },
            )
        };
        UnorderedMapUsizeCallable::insert_hash_value_type_callable(&raw mut (*that).callables, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeCallable>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<*mut Callable, usize>(callable, callable_id));
        callable_id
    }

    pub unsafe fn add_call(caller: *mut Callable, call_position: SourcePosition, callee: *mut Callable) {
        if caller.is_null() {
            // Ignore those for now.
            return;
        }
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        if call_position.source.is_valid() {
            let caller_id: usize = Self::add_function_definition(caller);
            let callee_id: usize = Self::add_function_definition(callee);
            rt::local!(call_pos, KythePosition);
            make_kythe_position(call_pos, &raw const call_position);
            let _call_pos = rt::guard(call_pos);
            {
                rt::temp!(t, KythePosition);
                ((**((*that).consumer as *const *const KytheConsumerVtable)).add_call)(
                    (*that).consumer,
                    KytheConsumerKind::Function as i32,
                    caller_id,
                    {
                        KythePosition::construct_copy(t.p(), call_pos);
                        t.live()
                    },
                    callee_id,
                );
            }
        }
    }

    /// Class fields
    pub unsafe fn add_class_field_definition(field: *const Field) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know that field already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeField>> =
            UnorderedMapUsizeField::find_ptr_2(&raw mut (*that).class_fields, &raw const field);
        if !eq::<*const Field, usize>(it, UnorderedMapUsizeField::end(&raw mut (*that).class_fields)) {
            return (*it.arrow()).second;
        }
        // Register this field.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &raw const (*field).pos);
        let _pos = rt::guard(pos);
        let field_id: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_definition)(
                (*that).consumer,
                KytheConsumerKind::ClassField as i32,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*field).name_and_type.name);
                    t.live()
                },
                {
                    KythePosition::construct_copy(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        UnorderedMapUsizeField::insert_hash_value_type_2(&raw mut (*that).class_fields, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeField>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<*const Field, usize>(field, field_id));
        field_id
    }

    pub unsafe fn add_class_field_use(use_position: SourcePosition, field: *const Field) {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let field_id: usize = Self::add_class_field_definition(field);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_use)(
                (*that).consumer,
                KytheConsumerKind::ClassField as i32,
                field_id,
                {
                    KythePosition::construct_copy(t.p(), use_pos);
                    t.live()
                },
            );
        }
    }

    /// Bindings
    pub unsafe fn add_binding_definition(binding: *mut Binding<LocalValue>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = Binding::<LocalValue>::unique_index(binding);
        Self::add_binding_definition_impl(
            binding_index,
            Binding::<LocalValue>::name(binding),
            &Binding::<LocalValue>::declaration_position(binding),
        )
    }

    pub unsafe fn add_binding_definition_local_label(binding: *mut Binding<LocalLabel>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = Binding::<LocalLabel>::unique_index(binding);
        Self::add_binding_definition_impl(
            binding_index,
            Binding::<LocalLabel>::name(binding),
            &Binding::<LocalLabel>::declaration_position(binding),
        )
    }

    pub unsafe fn add_binding_definition_impl(
        binding_index: usize,
        name: *const basic_string<i8>,
        ident_pos: *const SourcePosition,
    ) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the binding already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>> =
            UnorderedMapUsizeUsize::find_usize_usize(&raw mut (*that).local_bindings, &raw const binding_index);
        if !eq::<usize, usize>(it, UnorderedMapUsizeUsize::end(&raw mut (*that).local_bindings)) {
            return (*it.arrow()).second;
        }
        // Register this binding.
        let binding_id: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_definition)(
                (*that).consumer,
                KytheConsumerKind::Variable as i32,
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), ident_pos);
                    t_2.live()
                },
            )
        };
        UnorderedMapUsizeUsize::insert_hash_value_type_usize(&raw mut (*that).local_bindings, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeUsize>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<usize, usize>(binding_index, binding_id));
        binding_id
    }

    pub unsafe fn add_binding_use(use_position: SourcePosition, binding: *mut Binding<LocalValue>) {
        check_2!(binding, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_use)(
                (*that).consumer,
                KytheConsumerKind::Variable as i32,
                binding_id,
                {
                    KythePosition::construct_copy(t.p(), use_pos);
                    t.live()
                },
            );
        }
    }

    pub unsafe fn add_binding_use_local_label(use_position: SourcePosition, binding: *mut Binding<LocalLabel>) {
        check_2!(binding, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition_local_label(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_use)(
                (*that).consumer,
                KytheConsumerKind::Variable as i32,
                binding_id,
                {
                    KythePosition::construct_copy(t.p(), use_pos);
                    t.live()
                },
            );
        }
    }

    /// Types
    pub unsafe fn add_type_definition(type_decl: *const Declarable) -> usize {
        check_2!(type_decl, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know that type already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeDeclarable>> =
            UnorderedMapUsizeDeclarable::find_ptr_2(&raw mut (*that).types, &raw const type_decl);
        if !eq::<*const Declarable, usize>(it, UnorderedMapUsizeDeclarable::end(&raw mut (*that).types)) {
            return (*it.arrow()).second;
        }
        // Register this type.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &Declarable::identifier_position(type_decl));
        let _pos = rt::guard(pos);
        let type_id: usize = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_definition)(
                (*that).consumer,
                KytheConsumerKind::Type as i32,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        ((**(type_decl as *const *const DeclarableVtable)).type_name)(type_decl),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    KythePosition::construct_copy(t_2.p(), pos);
                    t_2.live()
                },
            )
        };
        UnorderedMapUsizeDeclarable::insert_hash_value_type_2(&raw mut (*that).types, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeUsizeDeclarable>>::from___hash_value_type_hash_iterator(it), &mut make_pair::<*const Declarable, usize>(type_decl, type_id));
        type_id
    }

    pub unsafe fn add_type_use(use_position: SourcePosition, type_decl: *const Declarable) {
        check_2!(type_decl, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let type_id: usize = Self::add_type_definition(type_decl);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        {
            rt::temp!(t, KythePosition);
            ((**((*that).consumer as *const *const KytheConsumerVtable)).add_use)(
                (*that).consumer,
                KytheConsumerKind::Type as i32,
                type_id,
                {
                    KythePosition::construct_copy(t.p(), use_pos);
                    t.live()
                },
            );
        }
    }
}

// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/kythe-data.cc, src/torque/kythe-data.h

use crate::include::v8_maybe::Dtor;
use crate::lib::hash_table::{
    HashNodeUsizeCallable, HashNodeUsizeDeclarable, HashNodeUsizeField, HashNodeUsizeUsize, HashNodeUsizeValue,
    __hash_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapSourcePosition, UnorderedMapUsizeCallable, UnorderedMapUsizeDeclarable, UnorderedMapUsizeField,
    UnorderedMapUsizeUsize, UnorderedMapUsizeValue, __hash_map_const_iterator, __hash_map_iterator, eq,
};
use crate::lib::utility::make_pair;
use crate::src::base::contextual::{Construct, ContextualVariable};
use crate::src::base::logging::check_2;
use crate::src::torque::declarable::{Callable, Declarable, Value};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::Field;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KythePosition {
    pub file_path: string,
    pub start_offset: usize,
    pub end_offset: usize,
}

impl KythePosition {
    #[inline]
    pub unsafe fn new() -> Self { Self { file_path: string::new(), start_offset: 0, end_offset: 0 } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            file_path: string::new_copy(&raw const (*other).file_path),
            start_offset: (*other).start_offset,
            end_offset: (*other).end_offset,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).file_path); }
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

impl KytheConsumer {
    #[inline(always)]
    pub unsafe fn dyn_add_definition(
        this: *mut Self,
        kind: KytheConsumerKind,
        name: *mut string,
        pos: *mut KythePosition,
    ) -> usize {
        ((**(this as *const *const KytheConsumerVtable)).add_definition)(this, kind as i32, name, pos)
    }

    #[inline(always)]
    pub unsafe fn dyn_add_definition_with_is_extern(
        this: *mut Self,
        kind: KytheConsumerKind,
        name: *mut string,
        pos: *mut KythePosition,
        is_extern: bool,
        readable_name: *mut string,
    ) -> usize {
        ((**(this as *const *const KytheConsumerVtable)).add_definition_2)(
            this,
            kind as i32,
            name,
            pos,
            is_extern,
            readable_name,
        )
    }

    #[inline(always)]
    pub unsafe fn add_use(this: *mut Self, kind: KytheConsumerKind, entity: usize, use_pos: *mut KythePosition) {
        ((**(this as *const *const KytheConsumerVtable)).add_use)(this, kind as i32, entity, use_pos)
    }

    #[inline(always)]
    pub unsafe fn add_call(
        this: *mut Self,
        kind: KytheConsumerKind,
        caller_entity: usize,
        call_pos: *mut KythePosition,
        callee_entity: usize,
    ) {
        ((**(this as *const *const KytheConsumerVtable)).add_call)(
            this,
            kind as i32,
            caller_entity,
            call_pos,
            callee_entity,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumerVtable {
    pub destroy: unsafe fn(*mut KytheConsumer),
    pub delete: unsafe fn(*mut KytheConsumer),
    pub add_definition: unsafe fn(*mut KytheConsumer, i32, *mut string, *mut KythePosition) -> usize,
    pub add_definition_2:
        unsafe fn(*mut KytheConsumer, i32, *mut string, *mut KythePosition, bool, *mut string) -> usize,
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

rt::forward!(KytheData as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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

rt::forward!(KytheData as Construct: construct(this: *mut Self) = Self::construct);

pub unsafe fn make_kythe_position(ret: *mut KythePosition, pos: *const SourcePosition) {
    *ret = KythePosition::new();
    let _p = rt::guard(ret);
    if (*pos).source.is_valid() {
        string::assign_str_str_2(&raw mut (*ret).file_path, SourceFileMap::path_from_v8_root((*pos).source));
    } else {
        string::assign_str_2(&raw mut (*ret).file_path, c"UNKNOWN".as_ptr());
    }
    (*ret).start_offset = (*pos).start.offset as usize;
    (*ret).end_offset = (*pos).end.offset as usize;
    core::mem::forget(_p);
}

impl KytheData {
    /// Constants
    pub unsafe fn add_constant_definition(constant: *const Value) -> usize {
        rt::dcheck!(
            Declarable::is_namespace_constant(constant as *const Declarable)
                || Declarable::is_extern_constant(constant as *const Declarable)
        );
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the constant already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeValue>> =
            UnorderedMapUsizeValue::find_mut_4(&raw mut (*that).constants, &raw const constant);
        if !eq(it, UnorderedMapUsizeValue::end_mut(&raw mut (*that).constants)) {
            return (*it.arrow()).second;
        }
        // Register this constant.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &raw const (*Value::name(constant)).base.pos);
        let _pos = rt::guard(pos);
        let constant_id: usize = KytheConsumer::dyn_add_definition(
            (*that).consumer,
            KytheConsumerKind::Constant,
            &mut rt::scoped(string::new_copy(&raw const (*Value::name(constant)).value)).0,
            &mut rt::scoped(KythePosition::new_copy(pos)).0,
        );
        UnorderedMapUsizeValue::insert_hash_value_type(
            &raw mut (*that).constants,
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            &mut make_pair(constant, constant_id),
        );
        constant_id
    }

    pub unsafe fn add_constant_use(use_position: SourcePosition, constant: *const Value) {
        rt::dcheck!(
            Declarable::is_namespace_constant(constant as *const Declarable)
                || Declarable::is_extern_constant(constant as *const Declarable)
        );
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let constant_id: usize = Self::add_constant_definition(constant);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        KytheConsumer::add_use(
            (*that).consumer,
            KytheConsumerKind::Constant,
            constant_id,
            &mut rt::scoped(KythePosition::new_copy(use_pos)).0,
        );
    }

    /// Callables
    pub unsafe fn add_function_definition(callable: *mut Callable) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the caller already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>> =
            UnorderedMapUsizeCallable::find_mut_4(&raw mut (*that).callables, &raw const callable);
        if !eq(it, UnorderedMapUsizeCallable::end_mut(&raw mut (*that).callables)) {
            return (*it.arrow()).second;
        }
        // Register this callable.
        let ident_pos: SourcePosition = Declarable::identifier_position(callable as *const Declarable);
        let callable_id: usize = {
            rt::temp!(t, string);
            rt::temp!(t_2, KythePosition);
            rt::temp!(t_3, string);
            KytheConsumer::dyn_add_definition_with_is_extern(
                (*that).consumer,
                KytheConsumerKind::Function,
                {
                    *t.p() = string::new_copy(Callable::external_name(callable));
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), &raw const ident_pos);
                    t_2.live()
                },
                Callable::is_external(callable),
                {
                    *t_3.p() = string::new_copy(Callable::readable_name(callable));
                    t_3.live()
                },
            )
        };
        UnorderedMapUsizeCallable::insert_hash_value_type(
            &raw mut (*that).callables,
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            &mut make_pair(callable, callable_id),
        );
        callable_id
    }

    pub unsafe fn add_call(caller: *mut Callable, call_position: SourcePosition, callee: *mut Callable) {
        if caller.is_null() {
            // Ignore those for now.
            return;
        }
        rt::dcheck!(!caller.is_null());
        rt::dcheck!(!callee.is_null());
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        if call_position.source.is_valid() {
            let caller_id: usize = Self::add_function_definition(caller);
            let callee_id: usize = Self::add_function_definition(callee);
            rt::local!(call_pos, KythePosition);
            make_kythe_position(call_pos, &raw const call_position);
            let _call_pos = rt::guard(call_pos);
            KytheConsumer::add_call(
                (*that).consumer,
                KytheConsumerKind::Function,
                caller_id,
                &mut rt::scoped(KythePosition::new_copy(call_pos)).0,
                callee_id,
            );
        }
    }

    /// Class fields
    pub unsafe fn add_class_field_definition(field: *const Field) -> usize {
        rt::dcheck!(!field.is_null());
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know that field already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeField>> =
            UnorderedMapUsizeField::find_mut_4(&raw mut (*that).class_fields, &raw const field);
        if !eq(it, UnorderedMapUsizeField::end_mut(&raw mut (*that).class_fields)) {
            return (*it.arrow()).second;
        }
        // Register this field.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &raw const (*field).pos);
        let _pos = rt::guard(pos);
        let field_id: usize = KytheConsumer::dyn_add_definition(
            (*that).consumer,
            KytheConsumerKind::ClassField,
            &mut rt::scoped(string::new_copy(&raw const (*field).name_and_type.name)).0,
            &mut rt::scoped(KythePosition::new_copy(pos)).0,
        );
        UnorderedMapUsizeField::insert_hash_value_type(
            &raw mut (*that).class_fields,
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            &mut make_pair(field, field_id),
        );
        field_id
    }

    pub unsafe fn add_class_field_use(use_position: SourcePosition, field: *const Field) {
        rt::dcheck!(!field.is_null());
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let field_id: usize = Self::add_class_field_definition(field);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        KytheConsumer::add_use(
            (*that).consumer,
            KytheConsumerKind::ClassField,
            field_id,
            &mut rt::scoped(KythePosition::new_copy(use_pos)).0,
        );
    }

    /// Bindings
    pub unsafe fn add_binding_definition(binding: *mut Binding<LocalValue>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = Binding::unique_index(binding);
        Self::add_binding_definition_impl(
            binding_index,
            Binding::name(binding),
            &Binding::declaration_position(binding),
        )
    }

    pub unsafe fn add_binding_definition_local_label(binding: *mut Binding<LocalLabel>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = Binding::unique_index(binding);
        Self::add_binding_definition_impl(
            binding_index,
            Binding::name(binding),
            &Binding::declaration_position(binding),
        )
    }

    pub unsafe fn add_binding_definition_impl(
        binding_index: usize,
        name: *const string,
        ident_pos: *const SourcePosition,
    ) -> usize {
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know the binding already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>> =
            UnorderedMapUsizeUsize::find_mut_4(&raw mut (*that).local_bindings, &raw const binding_index);
        if !eq(it, UnorderedMapUsizeUsize::end_mut(&raw mut (*that).local_bindings)) {
            return (*it.arrow()).second;
        }
        // Register this binding.
        let binding_id: usize = {
            rt::temp!(t, string);
            rt::temp!(t_2, KythePosition);
            KytheConsumer::dyn_add_definition(
                (*that).consumer,
                KytheConsumerKind::Variable,
                {
                    *t.p() = string::new_copy(name);
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), ident_pos);
                    t_2.live()
                },
            )
        };
        UnorderedMapUsizeUsize::insert_hash_value_type(
            &raw mut (*that).local_bindings,
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            &mut make_pair(binding_index, binding_id),
        );
        binding_id
    }

    pub unsafe fn add_binding_use(use_position: SourcePosition, binding: *mut Binding<LocalValue>) {
        check_2!(binding, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        KytheConsumer::add_use(
            (*that).consumer,
            KytheConsumerKind::Variable,
            binding_id,
            &mut rt::scoped(KythePosition::new_copy(use_pos)).0,
        );
    }

    pub unsafe fn add_binding_use_local_label(use_position: SourcePosition, binding: *mut Binding<LocalLabel>) {
        check_2!(binding, c"binding");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition_local_label(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        KytheConsumer::add_use(
            (*that).consumer,
            KytheConsumerKind::Variable,
            binding_id,
            &mut rt::scoped(KythePosition::new_copy(use_pos)).0,
        );
    }

    /// Types
    pub unsafe fn add_type_definition(type_decl: *const Declarable) -> usize {
        check_2!(type_decl, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        // Check if we know that type already.
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeDeclarable>> =
            UnorderedMapUsizeDeclarable::find_mut_4(&raw mut (*that).types, &raw const type_decl);
        if !eq(it, UnorderedMapUsizeDeclarable::end_mut(&raw mut (*that).types)) {
            return (*it.arrow()).second;
        }
        // Register this type.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, &Declarable::identifier_position(type_decl));
        let _pos = rt::guard(pos);
        let type_id: usize = KytheConsumer::dyn_add_definition(
            (*that).consumer,
            KytheConsumerKind::Type,
            &mut rt::scoped(string::with_value(Declarable::dyn_type_name(type_decl), rt::zeroed!(allocator<i8>))).0,
            &mut rt::scoped(KythePosition::new_copy(pos)).0,
        );
        UnorderedMapUsizeDeclarable::insert_hash_value_type(
            &raw mut (*that).types,
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            &mut make_pair(type_decl, type_id),
        );
        type_id
    }

    pub unsafe fn add_type_use(use_position: SourcePosition, type_decl: *const Declarable) {
        check_2!(type_decl, c"type_decl");
        let that: *mut Self = ContextualVariable::<Self, Self>::get();
        let type_id: usize = Self::add_type_definition(type_decl);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, &raw const use_position);
        let _use_pos = rt::guard(use_pos);
        KytheConsumer::add_use(
            (*that).consumer,
            KytheConsumerKind::Type,
            type_id,
            &mut rt::scoped(KythePosition::new_copy(use_pos)).0,
        );
    }
}

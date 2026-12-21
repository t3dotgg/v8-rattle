// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/kythe-data.cc, src/torque/kythe-data.h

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
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::check_2;
use crate::src::torque::declarable::{Callable, Declarable, Value};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::types::Field;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            file_path: string::new_copy(other.file_path.p()),
            start_offset: other.start_offset,
            end_offset: other.end_offset,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.file_path.destroy(); }
}

impl rt::Destroy for KythePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut KythePosition) { KythePosition::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KytheConsumer {
    pub vptr: Ptr<rt::Table>,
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
        &self,
        kind: KytheConsumerKind,
        name: Ptr<string>,
        pos: Ptr<KythePosition>,
    ) -> usize {
        ((*self.p().cast::<Ptr<KytheConsumerVtable>>()).add_definition)(
            self.p().raw(),
            kind as i32,
            name.raw(),
            pos.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_add_definition_with_is_extern(
        &self,
        kind: KytheConsumerKind,
        name: Ptr<string>,
        pos: Ptr<KythePosition>,
        is_extern: bool,
        readable_name: Ptr<string>,
    ) -> usize {
        ((*self.p().cast::<Ptr<KytheConsumerVtable>>()).add_definition_2)(
            self.p().raw(),
            kind as i32,
            name.raw(),
            pos.raw(),
            is_extern,
            readable_name.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn add_use(&self, kind: KytheConsumerKind, entity: usize, use_pos: Ptr<KythePosition>) {
        ((*self.p().cast::<Ptr<KytheConsumerVtable>>()).add_use)(self.p().raw(), kind as i32, entity, use_pos.raw())
    }

    #[inline(always)]
    pub unsafe fn add_call(
        &self,
        kind: KytheConsumerKind,
        caller_entity: usize,
        call_pos: Ptr<KythePosition>,
        callee_entity: usize,
    ) {
        ((*self.p().cast::<Ptr<KytheConsumerVtable>>()).add_call)(
            self.p().raw(),
            kind as i32,
            caller_entity,
            call_pos.raw(),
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
    pub consumer: Ptr<KytheConsumer>,
    pub constants: UnorderedMapUsizeValue,
    pub callables: UnorderedMapUsizeCallable,
    pub field_uses: UnorderedMapSourcePosition,
    pub local_bindings: UnorderedMapUsizeUsize,
    pub types: UnorderedMapUsizeDeclarable,
    pub class_fields: UnorderedMapUsizeField,
}

impl KytheData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.class_fields.destroy_4();
        self.types.destroy_4();
        self.local_bindings.destroy_4();
        self.field_uses.destroy_3();
        self.callables.destroy_4();
        self.constants.destroy_4();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().constants = UnorderedMapUsizeValue::new();
        self.m().callables = UnorderedMapUsizeCallable::new();
        self.m().field_uses = UnorderedMapSourcePosition::new();
        self.m().local_bindings = UnorderedMapUsizeUsize::new();
        self.m().types = UnorderedMapUsizeDeclarable::new();
        self.m().class_fields = UnorderedMapUsizeField::new();
    }

    #[inline]
    pub unsafe fn set_consumer(consumer: Ptr<KytheConsumer>) {
        ContextualVariable::<Self, Self>::get().m().consumer = consumer;
    }
}

impl rt::Destroy for KytheData {
    #[inline(always)]
    unsafe fn destroy(this: *mut KytheData) { KytheData::destroy(&*this) }
}

pub unsafe fn make_kythe_position(ret: Ptr<KythePosition>, pos: Ptr<SourcePosition>) {
    *ret.m() = KythePosition::new();
    let _p = rt::guard(ret);
    if pos.source.is_valid() {
        ret.file_path.assign_str_str_2(SourceFileMap::path_from_v8_root(pos.source));
    } else {
        ret.file_path.assign_str_2(c"UNKNOWN".p());
    }
    ret.m().start_offset = pos.start.offset as usize;
    ret.m().end_offset = pos.end.offset as usize;
    core::mem::forget(_p);
}

impl KytheData {
    /// Constants
    pub unsafe fn add_constant_definition(constant: Ptr<Value>) -> usize {
        rt::dcheck!(Declarable::is_namespace_constant(&*constant) || Declarable::is_extern_constant(&*constant));
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        // Check if we know the constant already.
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeValue>>> = that.constants.find_mut_4(constant.p());
        if !eq(it, that.constants.end_mut()) {
            return it.arrow().second;
        }
        // Register this constant.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, constant.name().pos.p());
        let _pos = rt::guard(pos);
        let constant_id: usize = that.consumer.dyn_add_definition(
            KytheConsumerKind::Constant,
            Ptr::to(&mut rt::scoped(string::new_copy(constant.name().value.p())).0),
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(pos)).0),
        );
        that.constants.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<Ptr<Value>>, Ptr<usize>, _, _, Ptr<Value>, usize>(constant, constant_id)),
        );
        constant_id
    }

    pub unsafe fn add_constant_use(use_position: SourcePosition, constant: Ptr<Value>) {
        rt::dcheck!(Declarable::is_namespace_constant(&*constant) || Declarable::is_extern_constant(&*constant));
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let constant_id: usize = Self::add_constant_definition(constant);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, use_position.p());
        let _use_pos = rt::guard(use_pos);
        that.consumer.add_use(
            KytheConsumerKind::Constant,
            constant_id,
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(use_pos)).0),
        );
    }

    /// Callables
    pub unsafe fn add_function_definition(callable: Ptr<Callable>) -> usize {
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        // Check if we know the caller already.
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeCallable>>> =
            that.callables.find_mut_4(callable.p());
        if !eq(it, that.callables.end_mut()) {
            return it.arrow().second;
        }
        // Register this callable.
        let ident_pos: SourcePosition = callable.identifier_position();
        let callable_id: usize = {
            rt::temp!(t, string);
            rt::temp!(t_2, KythePosition);
            rt::temp!(t_3, string);
            that.consumer.dyn_add_definition_with_is_extern(
                KytheConsumerKind::Function,
                {
                    *t.p().m() = string::new_copy(callable.external_name());
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), ident_pos.p());
                    t_2.live()
                },
                callable.is_external(),
                {
                    *t_3.p().m() = string::new_copy(callable.readable_name());
                    t_3.live()
                },
            )
        };
        that.callables.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<Ptr<Callable>>, Ptr<usize>, _, _, Ptr<Callable>, usize>(
                callable,
                callable_id,
            )),
        );
        callable_id
    }

    pub unsafe fn add_call(caller: Ptr<Callable>, call_position: SourcePosition, callee: Ptr<Callable>) {
        if caller.is_null() {
            // Ignore those for now.
            return;
        }
        rt::dcheck!(!caller.is_null());
        rt::dcheck!(!callee.is_null());
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        if call_position.source.is_valid() {
            let caller_id: usize = Self::add_function_definition(caller);
            let callee_id: usize = Self::add_function_definition(callee);
            rt::local!(call_pos, KythePosition);
            make_kythe_position(call_pos, call_position.p());
            let _call_pos = rt::guard(call_pos);
            that.consumer.add_call(
                KytheConsumerKind::Function,
                caller_id,
                Ptr::to(&mut rt::scoped(KythePosition::new_copy(call_pos)).0),
                callee_id,
            );
        }
    }

    /// Class fields
    pub unsafe fn add_class_field_definition(field: Ptr<Field>) -> usize {
        rt::dcheck!(!field.is_null());
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        // Check if we know that field already.
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeField>>> = that.class_fields.find_mut_4(field.p());
        if !eq(it, that.class_fields.end_mut()) {
            return it.arrow().second;
        }
        // Register this field.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, field.pos.p());
        let _pos = rt::guard(pos);
        let field_id: usize = that.consumer.dyn_add_definition(
            KytheConsumerKind::ClassField,
            Ptr::to(&mut rt::scoped(string::new_copy(field.name_and_type.name.p())).0),
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(pos)).0),
        );
        that.class_fields.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<Ptr<Field>>, Ptr<usize>, _, _, Ptr<Field>, usize>(field, field_id)),
        );
        field_id
    }

    pub unsafe fn add_class_field_use(use_position: SourcePosition, field: Ptr<Field>) {
        rt::dcheck!(!field.is_null());
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let field_id: usize = Self::add_class_field_definition(field);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, use_position.p());
        let _use_pos = rt::guard(use_pos);
        that.consumer.add_use(
            KytheConsumerKind::ClassField,
            field_id,
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(use_pos)).0),
        );
    }

    /// Bindings
    pub unsafe fn add_binding_definition(binding: Ptr<Binding<LocalValue>>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = binding.unique_index();
        Self::add_binding_definition_impl(binding_index, binding.name(), Ptr::to(&mut binding.declaration_position()))
    }

    pub unsafe fn add_binding_definition_local_label(binding: Ptr<Binding<LocalLabel>>) -> usize {
        check_2!(binding, c"binding");
        let binding_index: usize = binding.unique_index();
        Self::add_binding_definition_impl(binding_index, binding.name(), Ptr::to(&mut binding.declaration_position()))
    }

    pub unsafe fn add_binding_definition_impl(
        binding_index: usize,
        name: Ptr<string>,
        ident_pos: Ptr<SourcePosition>,
    ) -> usize {
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        // Check if we know the binding already.
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeUsize>>> =
            that.local_bindings.find_mut_4(binding_index.p());
        if !eq(it, that.local_bindings.end_mut()) {
            return it.arrow().second;
        }
        // Register this binding.
        let binding_id: usize = {
            rt::temp!(t, string);
            rt::temp!(t_2, KythePosition);
            that.consumer.dyn_add_definition(
                KytheConsumerKind::Variable,
                {
                    *t.p().m() = string::new_copy(name);
                    t.live()
                },
                {
                    make_kythe_position(t_2.p(), ident_pos);
                    t_2.live()
                },
            )
        };
        that.local_bindings.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<usize>, Ptr<usize>, _, _, usize, usize>(binding_index, binding_id)),
        );
        binding_id
    }

    pub unsafe fn add_binding_use(use_position: SourcePosition, binding: Ptr<Binding<LocalValue>>) {
        check_2!(binding, c"binding");
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, use_position.p());
        let _use_pos = rt::guard(use_pos);
        that.consumer.add_use(
            KytheConsumerKind::Variable,
            binding_id,
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(use_pos)).0),
        );
    }

    pub unsafe fn add_binding_use_local_label(use_position: SourcePosition, binding: Ptr<Binding<LocalLabel>>) {
        check_2!(binding, c"binding");
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let binding_id: usize = Self::add_binding_definition_local_label(binding);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, use_position.p());
        let _use_pos = rt::guard(use_pos);
        that.consumer.add_use(
            KytheConsumerKind::Variable,
            binding_id,
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(use_pos)).0),
        );
    }

    /// Types
    pub unsafe fn add_type_definition(type_decl: Ptr<Declarable>) -> usize {
        check_2!(type_decl, c"type_decl");
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        // Check if we know that type already.
        let it: __hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeDeclarable>>> =
            that.types.find_mut_4(type_decl.p());
        if !eq(it, that.types.end_mut()) {
            return it.arrow().second;
        }
        // Register this type.
        rt::local!(pos, KythePosition);
        make_kythe_position(pos, Ptr::to(&mut type_decl.identifier_position()));
        let _pos = rt::guard(pos);
        let type_id: usize = that.consumer.dyn_add_definition(
            KytheConsumerKind::Type,
            Ptr::to(&mut rt::scoped(string::with_value(type_decl.dyn_type_name(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(pos)).0),
        );
        that.types.insert_hash_value_type(
            __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
            Ptr::to(&mut make_pair::<Ptr<Ptr<Declarable>>, Ptr<usize>, _, _, Ptr<Declarable>, usize>(
                type_decl, type_id,
            )),
        );
        type_id
    }

    pub unsafe fn add_type_use(use_position: SourcePosition, type_decl: Ptr<Declarable>) {
        check_2!(type_decl, c"type_decl");
        let that: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let type_id: usize = Self::add_type_definition(type_decl);
        rt::local!(use_pos, KythePosition);
        make_kythe_position(use_pos, use_position.p());
        let _use_pos = rt::guard(use_pos);
        that.consumer.add_use(
            KytheConsumerKind::Type,
            type_id,
            Ptr::to(&mut rt::scoped(KythePosition::new_copy(use_pos)).0),
        );
    }
}

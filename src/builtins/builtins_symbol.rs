// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-symbol.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_symbol;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-symbol-objects

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-symbol-objects

/// https://tc39.es/ecma262/#sec-symbol-constructor
pub unsafe fn builtin_impl_symbol_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_undefined(args.new_target().deref_heap_object()) {
        // [[Construct]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::NotConstructor,
                    FactoryBase::<Factory>::symbol_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Call]]
    let result =
        DirectHandle::<Symbol>::from_handle(Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old));
    let mut description = args.at_or_undefined(isolate, 1);
    if !is_undefined_object(description.deref_object()) {
        if !Object::to_string_object_handle(isolate, description).to_object(&raw mut description) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        Symbol::set_description(
            result.arrow().arrow().arrow(),
            <TaggedUnion<Union<String, Undefined>>>::from_tagged::<String>(cast::<
                TaggedObject,
                Tagged<String>,
                String,
                Object,
            >(description.deref_object())),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SymbolConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // -----------------------------------------------------------------------------
        // https://tc39.es/ecma262/#sec-symbol-objects

        // https://tc39.es/ecma262/#sec-symbol-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-symbol.for
pub unsafe fn builtin_impl_symbol_for(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let key_obj = args.at_or_undefined(isolate, 1);
    let mut key = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, key_obj).to(&raw mut key) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        Isolate::symbol_for(isolate, RootIndex::PublicSymbolTable, key, false).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn SymbolFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-symbol.for
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_for(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-symbol.keyfor
pub unsafe fn builtin_impl_symbol_key_for(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = args.at_or_undefined(isolate, 1);
    if !is_symbol(obj.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<Handle<Object>, Object>(
                    Isolate::factory(isolate),
                    MessageTemplate::SymbolKeyFor,
                    obj,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let symbol = cast::<Handle<Object>, Handle<Symbol>, Symbol, Object>(obj);
    let mut result = TaggedObject::new();
    if Symbol::is_in_public_symbol_table(symbol.arrow().arrow()) {
        TaggedObject::assign(&raw mut result, Symbol::description(symbol.arrow().arrow()).base.base);
    } else {
        TaggedObject::assign(&raw mut result, ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    result
}

impl CppBuiltin {
    pub unsafe fn SymbolKeyFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-symbol.keyfor
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_key_for(args, isolate).base.ptr()
    }
}

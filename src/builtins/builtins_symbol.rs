// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-symbol.cc

use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_3, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_symbol;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_string};

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-symbol-objects

// -----------------------------------------------------------------------------
// https://tc39.es/ecma262/#sec-symbol-objects

/// https://tc39.es/ecma262/#sec-symbol-constructor
pub unsafe fn builtin_impl_symbol_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_undefined(args.new_target().deref_heap_object()) {
        // [[Construct]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::NotConstructor,
                FactoryBase::symbol_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    // [[Call]]
    let result = DirectHandle::from_handle(Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old));
    let mut description = args.at_or_undefined(isolate, 1);
    if !is_undefined_object(description.deref_object()) {
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut description,
            Object::to_string::<_, MaybeHandle<String>, _>(isolate, description)
        );
        Symbol::set_description(
            result.arrow().arrow().arrow(),
            TaggedUnion::from_tagged(cast::<String, Object, _, Tagged<String>>(description.deref_object())),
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
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-symbol.for
pub unsafe fn builtin_impl_symbol_for(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let key_obj = args.at_or_undefined(isolate, 1);
    let mut key = Handle::<String>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut key,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, key_obj)
    );
    TaggedObject::from_tagged_impl(
        Isolate::symbol_for(isolate, RootIndex::PublicSymbolTable, key, false).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn SymbolFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-symbol.for
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_for(args, isolate).base.ptr()
    }
}

/// https://tc39.es/ecma262/#sec-symbol.keyfor
pub unsafe fn builtin_impl_symbol_key_for(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = args.at_or_undefined(isolate, 1);
    if !is_symbol(obj.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_handle(MessageTemplate::SymbolKeyFor, obj)
        );
    }
    let symbol = cast::<Symbol, Object, _, Handle<Symbol>>(obj);
    let mut result = TaggedObject::new();
    if Symbol::is_in_public_symbol_table(symbol.arrow().arrow()) {
        TaggedObject::assign(&raw mut result, Symbol::description(symbol.arrow().arrow()).base.base);
        rt::dcheck!(is_string(result));
    } else {
        TaggedObject::assign(&raw mut result, ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    // DCHECK_EQ(isolate->heap()->public_symbol_table()->slow_reverse_lookup(*symbol), result);
    result
}

impl CppBuiltin {
    pub unsafe fn SymbolKeyFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-symbol.keyfor
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_symbol_key_for(args, isolate).base.ptr()
    }
}

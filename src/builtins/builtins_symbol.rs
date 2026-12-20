// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-symbol.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle_Symbol, HandleScope, Handle_String_};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_String__Object_Tagged, Cast_Symbol_Object_Handle};
use crate::src::objects::heap_object::IsSymbol;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};

pub unsafe fn Builtin_Impl_SymbolConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_InternalizedString(
                    Isolate::factory(isolate__),
                    message_template::kNotConstructor,
                    FactoryBase_Factory::Symbol_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Call]]
    let result = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld));
    let mut description = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    if !IsUndefined(description.op_deref()) {
        let isolate___2 = isolate;
        if !Object::ToString_Object_Handle(isolate, description).To_Object(&raw mut description) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        Symbol::set_description(
            result.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_String__Undefined::new_String_(Cast_String__Object_Tagged(
                description.op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            UPDATE_WRITE_BARRIER,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn SymbolConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SymbolConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SymbolFor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let key_obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    let mut key = Handle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, key_obj).To_String_(&raw mut key) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Isolate::SymbolFor(isolate, root_index::kPublicSymbolTable, key, false).op_deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn SymbolFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SymbolFor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SymbolKeyFor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    if !IsSymbol(obj.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(Isolate::factory(isolate__), message_template::kSymbolKeyFor, obj)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let symbol = Cast_Symbol_Object_Handle(obj, SourceLocation::CurrentIfDebug());
    let mut result = Tagged_Object::new();
    if Symbol::is_in_public_symbol_table(symbol.op_arrow().op_arrow()) {
        Tagged_Object::op_assign(&raw mut result, Symbol::description(symbol.op_arrow().op_arrow()).base.base);
    } else {
        Tagged_Object::op_assign(
            &raw mut result,
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    result
}

impl CppBuiltin {
    pub unsafe fn SymbolKeyFor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SymbolKeyFor(args, isolate).base.ptr()
    }
}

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
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::IsSymbol;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::roots::roots::{ReadOnlyRoots, root_index};

pub unsafe fn Builtin_Impl_SymbolConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                    Isolate::factory(isolate__),
                    message_template::kNotConstructor,
                    FactoryBase::<Factory>::internal_Symbol_string_797b6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Call]]
    let result = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
        Isolate::factory(isolate),
        allocation_type::kOld,
    ));
    let mut description = args.atOrUndefined(isolate, 1);
    if !IsUndefined(description.internal_op_deref_const_2e33d()) {
        let isolate___2 = isolate;
        if !Object::ToString_Object_Handle(isolate, description)
            .internal_To_T_const_80_6436d::<Object>(&raw mut description)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        Symbol::set_description(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    description.internal_op_deref_const_2e33d(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn SymbolConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_SymbolConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_SymbolFor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let key_obj = args.atOrUndefined(isolate, 1);
    let mut key = Handle::<String_>::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, key_obj).internal_To_T_const_80_722a3(&raw mut key) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Isolate::SymbolFor(isolate, root_index::kPublicSymbolTable, key, false)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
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
    let obj = args.atOrUndefined(isolate, 1);
    if !IsSymbol(obj.internal_op_deref_const_2e33d()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_Object(Isolate::factory(isolate__), message_template::kSymbolKeyFor, obj)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let symbol = internal_Cast_T_SourceLocation_520_d4b93::<Object, Symbol>(obj, SourceLocation::CurrentIfDebug());
    let mut result = Tagged_Object::new();
    if Symbol::is_in_public_symbol_table(symbol.internal_op_arrow_const_e867b().op_arrow()) {
        Tagged_Object::op_assign(
            &raw mut result,
            Symbol::description(symbol.internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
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

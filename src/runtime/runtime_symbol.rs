// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-symbol.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kThrowOnError};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Object, DirectHandle_String_, DirectHandle_Symbol, HandleScope, direct_handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{Cast_String__Object_Tagged, Cast_String__c240, Cast_Symbol_Object_Tagged};
use crate::src::objects::heap_object::{IsString, IsString_Tagged_HeapObject};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;

pub unsafe fn Runtime_CreatePrivateSymbol(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateSymbol(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let symbol =
        DirectHandle_Symbol::new_Symbol(Factory::NewPrivateSymbol(Isolate::factory(isolate), allocation_type::kOld));
    if args.length() == 1 {
        let description = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
        rt::check!(
            IsString(description.op_deref()) || IsUndefined(description.op_deref()),
            V8_Fatal,
            c"IsString(*description) || IsUndefined(*description)"
        );
        if IsString(description.op_deref()) {
            Symbol::set_description(
                symbol.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_String__Undefined::new_String_(Cast_String__Object_Tagged(
                    description.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(symbol.op_deref().base.base)
}

pub unsafe fn Runtime_CreatePrivateBrandSymbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateBrandSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateBrandSymbol(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let symbol = Factory::NewPrivateBrandSymbol(Isolate::factory(isolate), name);
    Tagged_Object::new_TaggedImpl_1_usize(symbol.op_deref().base.base)
}

pub unsafe fn Runtime_CreatePrivateNameSymbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateNameSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateNameSymbol(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let symbol = Factory::NewPrivateNameSymbol(Isolate::factory(isolate), name);
    Tagged_Object::new_TaggedImpl_1_usize(symbol.op_deref().base.base)
}

pub unsafe fn Runtime_SymbolDescriptiveString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SymbolDescriptiveString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SymbolDescriptiveString(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let symbol = DirectHandle_Symbol::new_Symbol(RuntimeArguments::at_Symbol(&raw const args, 0));
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendCStringLiteral_8(&raw mut builder, c"Symbol(".as_ptr() as *const [i8; 8]);
    if IsString_Tagged_HeapObject(Symbol::description(symbol.op_arrow().op_arrow().op_arrow()).base) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            direct_handle_String_(
                Cast_String__c240(
                    Symbol::description(symbol.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        );
    }
    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b')');
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_SymbolIsPrivate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SymbolIsPrivate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SymbolIsPrivate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let symbol =
        Cast_Symbol_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Symbol::is_any_private(symbol.op_arrow())).base.base.base,
    )
}

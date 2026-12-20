// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-symbol.cc

use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationType, ShouldThrow};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_string, is_string_heap_object};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_create_private_symbol(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_symbol_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_symbol_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_GE(1, args.length());
    let symbol = DirectHandle::from_handle(Factory::new_private_symbol(Isolate::factory(isolate), AllocationType::Old));
    if args.length() == 1 {
        let description = DirectHandle::from_handle(args.at::<Object>(0));
        check!(
            is_string(description.deref_object()) || is_undefined_object(description.deref_object()),
            c"IsString(*description) || IsUndefined(*description)"
        );
        if is_string(description.deref_object()) {
            Symbol::set_description(
                symbol.arrow().arrow().arrow(),
                TaggedUnion::from_tagged(cast::<String, Object, _, Tagged<String>>(description.deref_object())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_create_private_brand_symbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_brand_symbol_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_brand_symbol_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = DirectHandle::from_handle(args.at::<String>(0));
    let symbol = Factory::new_private_brand_symbol(Isolate::factory(isolate), name);
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_create_private_name_symbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_name_symbol_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_name_symbol_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = DirectHandle::from_handle(args.at::<String>(0));
    let symbol = Factory::new_private_name_symbol(Isolate::factory(isolate), name);
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_symbol_descriptive_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_symbol_descriptive_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_symbol_descriptive_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let symbol = DirectHandle::from_handle(args.at::<Symbol>(0));
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_c_string_literal::<8, _>(builder, rt::literal(b"Symbol(\0"));
    if is_string_heap_object(Symbol::description(symbol.arrow().arrow().arrow()).base) {
        IncrementalStringBuilder::append_string_string(
            builder,
            direct_handle_tagged::<String, Tagged<String>>(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(Symbol::description(
                    symbol.arrow().arrow().arrow(),
                )),
                isolate,
            ),
        );
    }
    IncrementalStringBuilder::append_character(builder, b')');
    return_result_or_failure!(isolate, IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError), String);
}

pub unsafe fn runtime_symbol_is_private(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_symbol_is_private_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_symbol_is_private_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let symbol = cast::<Symbol, Object, _, Tagged<Symbol>>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Symbol::is_any_private(symbol.arrow())).base.base.base,
    )
}

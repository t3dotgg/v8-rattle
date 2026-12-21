// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-symbol.cc

use crate::src::base::logging::check;
use crate::src::common::globals::{AllocationType, ShouldThrow};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure_2};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_create_private_symbol(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_symbol_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_symbol_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_GE(1, args.length());
    let symbol = <DirectHandle<Symbol>>::from_handle(isolate.factory().new_private_symbol(AllocationType::Old));
    if args.length() == 1 {
        let description = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
        check!(
            is_string(description.deref_object()) || is_undefined_object(description.deref_object()),
            c"IsString(*description) || IsUndefined(*description)"
        );
        if is_string(description.deref_object()) {
            symbol.set_description(
                TaggedUnion::from_tagged(cast::<String, Object, _, Tagged<String>>(description.deref_object())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_create_private_brand_symbol(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_brand_symbol_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_brand_symbol_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let symbol = isolate.factory().new_private_brand_symbol(name);
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_create_private_name_symbol(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_name_symbol_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_name_symbol_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let symbol = isolate.factory().new_private_name_symbol(name);
    TaggedObject::from_tagged_impl(symbol.deref().base.base)
}

pub unsafe fn runtime_symbol_descriptive_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_symbol_descriptive_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_symbol_descriptive_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let symbol = <DirectHandle<Symbol>>::from_handle(args.at::<Symbol, Handle_2<Symbol>>(0));
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_c_string_literal::<8, 8>(Ptr::new(rt::literal(b"Symbol(\0")));
    if is_string_heap_object(symbol.description().base) {
        builder.append_string_string(direct_handle_tagged(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(symbol.description()),
            isolate,
        ));
    }
    builder.append_character(b')');
    return_result_or_failure_2!(isolate, builder.finish(ShouldThrow::ThrowOnError));
}

pub unsafe fn runtime_symbol_is_private(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_symbol_is_private_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_symbol_is_private_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let symbol = cast::<Symbol, Object, _, Tagged<Symbol>>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(symbol.is_any_private()).base.base.base,
    )
}

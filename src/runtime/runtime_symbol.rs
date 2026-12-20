// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-symbol.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kThrowOnError};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{IsString, IsString_Tagged_HeapObject};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Union_String__Undefined};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;

pub unsafe fn Runtime_CreatePrivateSymbol(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateSymbol(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewPrivateSymbol(
        Isolate::factory(isolate),
        allocation_type::kOld,
    ));
    if args.length() == 1 {
        let description = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
        rt::check!(
            IsString(description.internal_op_deref_const_1a7e3())
                || IsUndefined(description.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsString(*description) || IsUndefined(*description)"
        );
        if IsString(description.internal_op_deref_const_1a7e3()) {
            Symbol::set_description(
                symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        description.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(symbol.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_CreatePrivateBrandSymbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateBrandSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateBrandSymbol(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let symbol = Factory::NewPrivateBrandSymbol(Isolate::factory(isolate), name);
    Tagged_Object::new_TaggedImpl_1_usize(symbol.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_CreatePrivateNameSymbol(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateNameSymbol(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateNameSymbol(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let symbol = Factory::NewPrivateNameSymbol(Isolate::factory(isolate), name);
    Tagged_Object::new_TaggedImpl_1_usize(symbol.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_SymbolDescriptiveString(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SymbolDescriptiveString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SymbolDescriptiveString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(args.at::<Symbol>(0));
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendCStringLiteral::<8, 8>(builder, c"Symbol(".as_ptr() as *const [i8; 8]);
    if IsString_Tagged_HeapObject(
        Symbol::description(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
    ) {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Symbol::description(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        );
    }
    IncrementalStringBuilder::AppendCharacter(builder, b')');
    let mut result__ = DirectHandle::<String_>::new();
    let isolate__ = isolate;
    if !IncrementalStringBuilder::Finish(builder, kThrowOnError).internal_To_T_const_289_0bbc7(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_SymbolIsPrivate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SymbolIsPrivate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SymbolIsPrivate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let symbol = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Symbol::is_any_private(symbol.op_arrow())).base.base.base,
    )
}

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/cputracemark-extension.cc, src/extensions/cputracemark-extension.h

use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Data, Local_FunctionTemplate, Local_Signature, Local_String_, Local_Value};
use crate::include::v8_maybe::Maybe_u32;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::String__ExternalOneByteStringResource;
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::span::span_i8;
use crate::src::base::strings::SNPrintF;

impl CpuTraceMarkExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local_String_,
    ) -> Local_FunctionTemplate {
        FunctionTemplate::New(
            isolate,
            Some(Self::Mark),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn Mark(info: *const FunctionCallbackInfo_Value) {
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsUint32(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_60(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First parameter to cputracemark() must be a unsigned int32.".as_ptr() as *const [i8; 60],
            );
            return;
        }
        // for non msvc build
        let param = Maybe_u32::ToChecked(&Value::Uint32Value(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
        ));
        let registers1 = rt::cpuid(0x4711 | (param << 16), 0u32);
        let magic_dummy: i32 = registers1[0] as i32;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtension_vtable {
    pub destroy: unsafe fn(*mut CpuTraceMarkExtension),
    pub delete: unsafe fn(*mut CpuTraceMarkExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut CpuTraceMarkExtension, *mut Isolate, usize) -> Local_FunctionTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtension {
    pub vptr: *const rt::Table,
    pub name_: *const i8,
    pub source_: *mut String__ExternalOneByteStringResource,
    pub dep_count_: i32,
    pub deps_: *mut *const i8,
    pub auto_enable_: bool,
    pub buffer_: [i8; 50],
}

pub static CpuTraceMarkExtension_VTABLE: rt::Const<(rt::VTable<CpuTraceMarkExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CpuTraceMarkExtension_vtable {
            destroy: CpuTraceMarkExtension::dtor,
            delete: |p0| unsafe {
                CpuTraceMarkExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
                CpuTraceMarkExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl CpuTraceMarkExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, fun_name: *const i8) {
        (*this).vptr = &raw const CpuTraceMarkExtension_VTABLE.0.0.slots as *const rt::Table;
        Extension::ctor(
            this as *mut Extension,
            c"v8/cpumark".as_ptr(),
            Self::BuildSource(&raw mut (*this).buffer_ as *mut i8, size_of::<[i8; 50]>(), fun_name),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).vptr = &raw const CpuTraceMarkExtension_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn BuildSource(buf: *mut i8, size: usize, fun_name: *const i8) -> *const i8 {
        SNPrintF(span_i8::new_i8_ptr(buf, size), c"native function %s();".as_ptr(), rt::va!(fun_name));
        buf
    }
}

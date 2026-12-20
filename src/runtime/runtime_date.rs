// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-date.cc

use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::tagged::Tagged_Object;

pub unsafe fn Runtime_DateCurrentTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DateCurrentTime(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DateCurrentTime(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase_Factory::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        JSDate::CurrentTimeValue(isolate),
    )
    .op_deref()
    .base
}

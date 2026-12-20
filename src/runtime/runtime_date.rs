// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-date.cc

use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::tagged::Tagged_Object;

pub unsafe fn Runtime_DateCurrentTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DateCurrentTime(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DateCurrentTime(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase::<Factory>::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        JSDate::CurrentTimeValue(isolate),
    )
    .internal_op_deref_const_8c205()
    .base
}

// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-date.cc

use crate::src::common::globals::{AllocationType, ArgumentsType};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::tagged::TaggedObject;

pub unsafe fn runtime_date_current_time(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_date_current_time_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_date_current_time_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase::<Factory>::new_number_from_int64::<Isolate, { AllocationType::Young as u8 }>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        JSDate::current_time_value(isolate),
    )
    .deref_3()
    .base
}

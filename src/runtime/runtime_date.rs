// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-date.cc

use crate::src::common::globals::AllocationType;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_date_current_time(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_date_current_time_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_date_current_time_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        JSDate::current_time_value(isolate),
    )
    .deref_2()
    .base
}

// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Name, DirectHandle_Object, Handle_Object, Handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::objects::casting::Cast_Name_Object_Handle;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::test_::cctest::copies::src::objects::casting::Cast_Object_Smi_Handle;

impl PropertyKey {
    #[inline]
    pub unsafe fn ctor_Smi_Handle(this: *mut Self, isolate: *mut Isolate, valid_key: Handle_Smi) {
        (*this).name_ = DirectHandle_Name::new();
        let mut valid_obj = Cast_Object_Smi_Handle(valid_key, SourceLocation::CurrentIfDebug());
        if Object::ToIntegerIndex(valid_obj.op_deref(), &raw mut (*this).index_) {
            return;
        }
        if IsNumber(valid_obj.op_deref()) {
            // Negative or out of range -> treat as named property.
            valid_obj = Handle_Object::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                DirectHandle_Object::new_Object(valid_obj),
                number_cache_mode::kBoth,
            ));
        }
        (*this).name_ =
            DirectHandle_Name::new_Name(Cast_Name_Object_Handle(valid_obj, SourceLocation::CurrentIfDebug()));
        if !Name::AsIntegerIndex((*this).name_.op_arrow().op_arrow().op_arrow(), &raw mut (*this).index_) {
            (*this).index_ = LookupIterator::kInvalidIndex;
            (*this).name_ = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), (*this).name_);
        }
    }
}

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h

use crate::src::common::globals::heap_object_reference_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{direct_handle_Object, direct_handle_Smi};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle::<Object>::new() };
        this.handle_ = MaybeDirectHandle::<Object>::new_T_259::<Object>(direct_handle_Object(object, isolate));
        this.reference_type_ = heap_object_reference_type::STRONG;
        this
    }

    #[inline]
    pub unsafe fn new_Smi(object: Tagged_Smi, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle::<Object>::new() };
        this.handle_ = MaybeDirectHandle::<Object>::new_T_259::<Smi>(direct_handle_Smi(object, isolate));
        this.reference_type_ = heap_object_reference_type::STRONG;
        this
    }
}

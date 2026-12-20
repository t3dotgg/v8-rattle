// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::union::JSAny;

impl Object {
    /// ES6 section 7.1.12 ToString
    #[inline]
    pub unsafe fn ToString_JSAny_DirectHandle(
        isolate: *mut Isolate,
        input: DirectHandle<JSAny>,
    ) -> MaybeDirectHandle<String_> {
        if IsString(input.internal_op_deref_const_8c205().base) {
            return MaybeDirectHandle::<String_>::new_T_259::<String_>(internal_Cast_T_SourceLocation_520_cef79::<
                JSAny,
                String_,
            >(
                input, SourceLocation::CurrentIfDebug()
            ));
        }
        Self::ConvertToString_DirectHandle(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, Self>(input, SourceLocation::CurrentIfDebug()),
        )
    }
}

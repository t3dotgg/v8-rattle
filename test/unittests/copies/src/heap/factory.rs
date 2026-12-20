// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_Isolate_ptr};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::name::{IsUniqueName_Tagged_HeapObject, Name};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::string_table::StringTable;

impl Factory {
    #[inline]
    pub unsafe fn InternalizeName_String_(this: *mut Self, name: Handle<String_>) -> Handle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName_Tagged_HeapObject(name.internal_op_deref_const_a21ff().base) {
            return Handle::<Name>::new_T_172::<String_>(name);
        }
        Handle::<Name>::new_T_172::<InternalizedString>(indirect_handle_Isolate_ptr::<InternalizedString>(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    String_,
                    String_,
                >(
                    name, SourceLocation::CurrentIfDebug()
                )),
            ),
            Self::isolate(this),
        ))
    }
}

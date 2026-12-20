// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::vector::{
    StaticOneByteVector_10, StaticOneByteVector_17, StaticOneByteVector_2, StaticOneByteVector_20,
    StaticOneByteVector_5, StaticOneByteVector_8,
};
use crate::src::common::globals::{AllocationHint, AllocationType, kTaggedAligned};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_ExternalString, DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString, DirectHandle_String_,
    Handle_ExternalString, Handle_Foreign, Handle_Name, Handle_String_, handle_Foreign,
    indirect_handle_InternalizedString_Isolate_ptr,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_Foreign_HeapObject_Tagged, Cast_String__String__Handle};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::IsInternalizedString_Tagged_HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::IsUniqueName_Tagged_HeapObject;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::Tagged_Map;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::src::base::vector::{
    StaticOneByteVector_15, StaticOneByteVector_3, StaticOneByteVector_31, StaticOneByteVector_53,
};

impl Factory {
    #[inline]
    pub unsafe fn InternalizeString_ExternalString(this: *mut Self, string: Handle_ExternalString) -> Handle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return Handle_String_::new_ExternalString(string);
        }
        Handle_String_::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_ExternalString(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeName_String_(this: *mut Self, name: Handle_String_) -> Handle_Name {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if IsUniqueName_Tagged_HeapObject(name.op_deref().base) {
            return Handle_Name::new_String_(name);
        }
        Handle_Name::new_InternalizedString(indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupString(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle_String_::new_String_(Cast_String__String__Handle(name, SourceLocation::CurrentIfDebug())),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_ExternalString_DirectHandle_ExternalString(
        this: *mut Self,
        string: DirectHandle_ExternalString,
    ) -> DirectHandle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return DirectHandle_String_::new_ExternalString_DirectHandle_ExternalString(string);
        }
        DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            DirectHandle_String_::new_ExternalString_DirectHandle_ExternalString(string),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_SeqOneByteString_DirectHandle_SeqOneByteString(
        this: *mut Self,
        string: DirectHandle_SeqOneByteString,
    ) -> DirectHandle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(string);
        }
        DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(string),
        ))
    }

    #[inline]
    pub unsafe fn InternalizeString_SeqTwoByteString_DirectHandle_SeqTwoByteString(
        this: *mut Self,
        string: DirectHandle_SeqTwoByteString,
    ) -> DirectHandle_String_ {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if IsInternalizedString_Tagged_HeapObject(string.op_deref().base) {
            return DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(string);
        }
        DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(StringTable::LookupString(
            Isolate::string_table(Self::isolate(this)),
            Self::isolate(this),
            DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(string),
        ))
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_10(
        this: *mut Self,
        str_: *const [i8; 10],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_10(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_15(
        this: *mut Self,
        str_: *const [i8; 15],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_15(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_17(
        this: *mut Self,
        str_: *const [i8; 17],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_17(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_20(
        this: *mut Self,
        str_: *const [i8; 20],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_20(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_2(
        this: *mut Self,
        str_: *const [i8; 2],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_2(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_31(
        this: *mut Self,
        str_: *const [i8; 31],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_31(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_3(
        this: *mut Self,
        str_: *const [i8; 3],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_3(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_53(
        this: *mut Self,
        str_: *const [i8; 53],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_53(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_5(
        this: *mut Self,
        str_: *const [i8; 5],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_5(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn NewStringFromStaticChars_8(
        this: *mut Self,
        str_: *const [i8; 8],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_8(str_),
            allocation,
        )
        .ToHandleChecked()
    }

    pub unsafe fn NewForeign_77(this: *mut Self, addr: usize, allocation_type: AllocationType) -> Handle_Foreign {
        // Statically ensure that it is safe to allocate foreigns in paged spaces.
        let map: Tagged_Map = FactoryBase_Factory::foreign_map(this as *mut FactoryBase_Factory).op_deref();
        let foreign = Cast_Foreign_HeapObject_Tagged(
            FactoryBase_Factory::AllocateRawWithImmortalMap(
                this as *mut FactoryBase_Factory,
                Map::instance_size(map.op_arrow()),
                allocation_type,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Foreign::init_foreign_address_77(foreign.op_arrow(), IsolateForSandbox::new_Isolate(Self::isolate(this)), addr);
        handle_Foreign(foreign, Self::isolate(this))
    }
}

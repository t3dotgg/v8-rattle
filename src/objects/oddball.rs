// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/oddball-inl.h, src/objects/oddball.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_Number, internal_handle_T_Isolate_ptr_72_a2e4f};
use crate::src::objects::casting::{
    Is_True, TryCast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, IsHeapNumber, IsOddball_Tagged_HeapObject};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    IsFalse_Tagged_HeapObject, IsNull, IsNull_Tagged_HeapObject, IsTrue_Tagged_HeapObject, IsUndefined,
    IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Number, Tagged_Object, Tagged_ReadOnly_Map, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_Number, TaggedMember_Smi, TaggedMember_String_, UnalignedDoubleMember,
};
use crate::src::objects::union::internal_Union_e13b5;

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Oddball {
    pub _empty: u8,
}

impl CastTraits_Oddball {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsOddball_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_False {
    pub _empty: u8,
}

impl CastTraits_False {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsFalse_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Null {
    pub _empty: u8,
}

impl CastTraits_Null {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsNull(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsNull_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_True {
    pub _empty: u8,
}

impl CastTraits_True {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsTrue_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Undefined {
    pub _empty: u8,
}

impl CastTraits_Undefined {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsUndefined(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsUndefined_Tagged_HeapObject(value) }
}

impl Oddball {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map, kind: u8) {
        PrimitiveHeapObject::ctor(this as *mut PrimitiveHeapObject, map);
        (*this).to_string_ = TaggedMember_String_::new();
        (*this).to_number_ = TaggedMember_Number::new();
        (*this).type_of_ = TaggedMember_String_::new();
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).kind_, Smi::FromInt(kind as i32));
    }

    /// Finish initializing the oddball's string and number fields once the read-
    /// only string table and HeapNumbers have been created.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn FinishInitialization(
        this: *mut Self,
        to_string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        to_number: Tagged_Number,
        type_of: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) {
        if IsHeapNumber(to_number.base) {
            Self::set_to_number_raw_as_bits(
                this,
                HeapNumber::value_as_bits(
                    internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, HeapNumber>, HeapNumber>(
                        to_number,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
        } else {
            Self::set_to_number_raw(this, Object::NumberValue_Tagged_Number(to_number));
        }
        Self::set_to_number(this, to_number, SKIP_WRITE_BARRIER);
        Self::set_to_string(this, to_string, SKIP_WRITE_BARRIER);
        Self::set_type_of(this, type_of, SKIP_WRITE_BARRIER);
    }
}

impl Null {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Oddball::ctor(this as *mut Oddball, AllocationWitness::roots(witness).null_map(), Oddball::kNull);
    }
}

impl Undefined {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Oddball::ctor(this as *mut Oddball, AllocationWitness::roots(witness).undefined_map(), Oddball::kUndefined);
    }
}

impl Boolean {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, kind: u8) {
        Oddball::ctor(this as *mut Oddball, AllocationWitness::roots(witness).boolean_map(), kind);
    }
}

impl True {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Boolean::ctor(this as *mut Boolean, witness, Oddball::kTrue);
    }
}

impl False {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Boolean::ctor(this as *mut Boolean, witness, Oddball::kFalse);
    }
}

impl Oddball {
    /// [to_number_raw]: Cached raw to_number computed at startup.
    #[inline]
    pub unsafe fn to_number_raw(this: *const Self) -> f64 {
        UnalignedDoubleMember::value(&raw const (*this).to_number_raw_)
    }

    /// [to_number_raw]: Cached raw to_number computed at startup.
    #[inline]
    pub unsafe fn set_to_number_raw(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).to_number_raw_, value);
    }

    #[inline]
    pub unsafe fn set_to_number_raw_as_bits(this: *mut Self, bits: usize) {
        // Bug(v8:8875): HeapNumber's double may be unaligned.
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*this).to_number_raw_, bits);
    }

    /// [to_string]: Cached to_string computed at startup.
    #[inline]
    pub unsafe fn to_string(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).to_string_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_to_string(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).to_string_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// [to_number]: Cached to_number computed at startup.
    #[inline]
    pub unsafe fn to_number(this: *const Self) -> Tagged_Number { (*this).to_number_.internal_load_const_8b84d() }

    #[inline]
    pub unsafe fn set_to_number(this: *mut Self, value: Tagged_Number, mode: WriteBarrierMode) {
        TaggedMember_Number::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).to_number_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// [typeof]: Cached type_of computed at startup.
    #[inline]
    pub unsafe fn type_of(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).type_of_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_type_of(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).type_of_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> u8 { (*this).kind_.internal_load_const_f32e3().value() as u8 }

    /// ES6 section 7.1.3 ToNumber for Boolean, Null, Undefined.
    #[inline]
    pub unsafe fn ToNumber(isolate: *mut Isolate, input: DirectHandle<Self>) -> Handle_Number {
        internal_handle_T_Isolate_ptr_72_a2e4f::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::to_number(input.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        )
    }
}

#[inline(always)]
pub unsafe fn IsBoolean(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsBoolean_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsBoolean_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsOddball_Tagged_HeapObject(obj)
        && (Oddball::kind(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Oddball>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        ) & Oddball::kNotBooleanMask)
            == 0
}

impl Boolean {
    #[inline(always)]
    pub unsafe fn ToBool(this: *const Self, isolate: *mut Isolate) -> bool {
        Is_True(&raw const (*this).base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Oddball {
    pub base: PrimitiveHeapObject,
    pub to_number_raw_: UnalignedDoubleMember,
    pub to_string_: TaggedMember_String_,
    pub to_number_: TaggedMember_Number,
    pub type_of_: TaggedMember_String_,
    pub kind_: TaggedMember_Smi,
}

impl Oddball {
    pub const kFalse: u8 = 0;

    pub const kTrue: u8 = 1;

    pub const kNotBooleanMask: u8 = !1;

    pub const kNull: u8 = 3;

    pub const kUndefined: u8 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Null {
    pub base: Oddball,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Undefined {
    pub base: Oddball,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Boolean {
    pub base: Oddball,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct True {
    pub base: Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct False {
    pub base: Boolean,
}

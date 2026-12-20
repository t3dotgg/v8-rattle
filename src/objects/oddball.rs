// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/oddball-inl.h, src/objects/oddball.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::heap_layout::AllowFrom;
use crate::src::objects::casting::{cast, is_heap_object, try_cast};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_oddball_heap_object};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    is_false, is_null, is_null_object, is_true, is_undefined, is_undefined_object,
};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, UnalignedDoubleMember};
use crate::src::objects::union::Number;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::{AllocationWitness, is_heap_number};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{ReadOnly, TaggedReadOnly};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Oddball {
    pub base: PrimitiveHeapObject,
    pub to_number_raw: UnalignedDoubleMember,
    pub to_string: TaggedMember<String>,
    pub to_number: TaggedMember<Number>,
    pub type_of: TaggedMember<String>,
    pub kind: TaggedMember<Smi>,
}

impl Oddball {
    pub const FALSE: u8 = 0;

    pub const TRUE: u8 = 1;

    pub const NOT_BOOLEAN_MASK: u8 = !1;

    pub const NULL: u8 = 3;

    pub const UNDEFINED: u8 = 4;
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

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsOddball {
    pub _empty: u8,
}

rt::forward!(CastTraitsOddball as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);

impl CastTraitsOddball {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_oddball_heap_object(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsFalse {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsNull {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsTrue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsUndefined {
    pub _empty: u8,
}

rt::forward!(CastTraitsFalse as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsNull as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsNull as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);
rt::forward!(CastTraitsTrue as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUndefined as AllowFrom<TaggedObject, ()>: allow_from(value: TaggedObject) -> bool = Self::allow_from);
rt::forward!(CastTraitsUndefined as AllowFrom<TaggedHeapObject, ()>: allow_from(value: TaggedHeapObject) -> bool = Self::allow_from_heap_object);

impl CastTraitsFalse {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_false(value) }
}

impl CastTraitsNull {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_null_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_null(value) }
}

impl CastTraitsTrue {
    #[inline]
    pub unsafe fn allow_from(value: TaggedHeapObject) -> bool { is_true(value) }
}

impl CastTraitsUndefined {
    #[inline]
    pub unsafe fn allow_from(value: TaggedObject) -> bool { is_undefined_object(value) }

    #[inline]
    pub unsafe fn allow_from_heap_object(value: TaggedHeapObject) -> bool { is_undefined(value) }
}

#[cfg(not(feature = "libv8.so"))]
impl Oddball {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>, kind: u8) {
        PrimitiveHeapObject::construct(this as *mut PrimitiveHeapObject, map);
        (*this).to_string = <TaggedMember<String>>::new();
        (*this).to_number = <TaggedMember<Number>>::new();
        (*this).type_of = <TaggedMember<String>>::new();
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).kind, Smi::from_int(kind as i32));
    }

    /// Finish initializing the oddball's string and number fields once the read-
    /// only string table and HeapNumbers have been created.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn finish_initialization(
        this: *mut Self,
        to_string: Tagged<String>,
        to_number: TaggedUnion<Number, TaggedObject>,
        type_of: Tagged<String>,
    ) {
        if is_heap_number(to_number.base) {
            Self::set_to_number_raw_as_bits(
                this,
                HeapNumber::value_as_bits(
                    cast::<TaggedUnion<Number, TaggedObject>, Tagged<HeapNumber>, HeapNumber, Number>(to_number)
                        .arrow(),
                ),
            );
        } else {
            Self::set_to_number_raw(this, Object::number_value(to_number));
        }
        Self::set_to_number(this, to_number, WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_to_string(this, to_string, WriteBarrierMode::SKIP_WRITE_BARRIER);
        Self::set_type_of(this, type_of, WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Null {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Oddball::construct(this as *mut Oddball, AllocationWitness::roots(witness).null_map(), Oddball::NULL);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Undefined {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Oddball::construct(this as *mut Oddball, AllocationWitness::roots(witness).undefined_map(), Oddball::UNDEFINED);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Boolean {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, kind: u8) {
        Oddball::construct(this as *mut Oddball, AllocationWitness::roots(witness).boolean_map(), kind);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl True {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Boolean::construct(this as *mut Boolean, witness, Oddball::TRUE);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl False {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Boolean::construct(this as *mut Boolean, witness, Oddball::FALSE);
    }
}

impl Oddball {
    /// [to_number_raw]: Cached raw to_number computed at startup.
    #[inline]
    pub unsafe fn to_number_raw(this: *const Self) -> f64 {
        UnalignedDoubleMember::value(&raw const (*this).to_number_raw)
    }

    /// [to_number_raw]: Cached raw to_number computed at startup.
    #[inline]
    pub unsafe fn set_to_number_raw(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).to_number_raw, value);
    }

    #[inline]
    pub unsafe fn set_to_number_raw_as_bits(this: *mut Self, bits: usize) {
        // Bug(v8:8875): HeapNumber's double may be unaligned.
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*this).to_number_raw, bits);
    }

    /// [to_string]: Cached to_string computed at startup.
    #[inline]
    pub unsafe fn to_string(this: *const Self) -> Tagged<String> { (*this).to_string.load() }

    #[inline]
    pub unsafe fn set_to_string(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).to_string, &raw mut (*this).base.base, value, mode);
    }

    /// [to_number]: Cached to_number computed at startup.
    #[inline]
    pub unsafe fn to_number(this: *const Self) -> TaggedUnion<Number, TaggedObject> { (*this).to_number.load_3() }

    #[inline]
    pub unsafe fn set_to_number(this: *mut Self, value: TaggedUnion<Number, TaggedObject>, mode: WriteBarrierMode) {
        <TaggedMember<Number>>::store_heap_object_ptr_2(
            &raw mut (*this).to_number,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// [typeof]: Cached type_of computed at startup.
    #[inline]
    pub unsafe fn type_of(this: *const Self) -> Tagged<String> { (*this).type_of.load() }

    #[inline]
    pub unsafe fn set_type_of(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).type_of, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> u8 { (*this).kind.load_smi().value() as u8 }

    /// ES6 section 7.1.3 ToNumber for Boolean, Null, Undefined.
    #[inline]
    pub unsafe fn to_number_with_isolate(isolate: *mut Isolate, input: DirectHandle<Self>) -> Handle<Number> {
        handle::<TaggedUnion<Number, TaggedObject>, Number>(Self::to_number(input.arrow().arrow().arrow()), isolate)
    }
}

#[inline(always)]
pub unsafe fn is_boolean(obj: TaggedObject) -> bool {
    let mut ho = TaggedHeapObject::new();
    try_cast::<TaggedObject, TaggedHeapObject, HeapObject, Object, (), (), (), (), (), (), false>(obj, &raw mut ho)
        && is_boolean_heap_object(ho)
}

#[inline(always)]
pub unsafe fn is_boolean_heap_object(obj: TaggedHeapObject) -> bool {
    is_oddball_heap_object(obj)
        && (Oddball::kind(cast::<TaggedHeapObject, Tagged<Oddball>, Oddball, HeapObject>(obj).arrow())
            & Oddball::NOT_BOOLEAN_MASK)
            == 0
}

impl Boolean {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self, isolate: *mut Isolate) -> bool {
        is_heap_object::<True, CastTraitsTrue>(&raw const (*this).base.base.base)
    }
}

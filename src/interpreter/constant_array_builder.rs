// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/constant-array-builder.cc, src/interpreter/constant-array-builder.h

use crate::lib::map::{MapU32F64, MapU32Smi, __map_iterator, eq};
use crate::lib::math::isnan_f64;
use crate::lib::tree::{TreeIteratorU32F64, TreeIteratorU32Smi, TreeNodeU32F64, TreeNodeU32Smi};
use crate::src::ast::ast::Call_2;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::base::hashing::hash_value_v_const;
use crate::src::base::hashmap::{KeyEqualityMatcher, TemplateHashMapImplIsizeIsize};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, MAX_UINT32};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::{BigintProcessor, Factory, RootsTable};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::AllocationTypeForInPlaceInternalizableString;
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, EmptyFixedArray, EmptyString, FactoryBase, Isolate, IteratorSymbol, NanValue,
    NewNumber, NewRawStringWithMap, NewTrustedFixedArray, ReadOnlyRoots, TheHoleValue,
};
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::numbers::conversions::{Construct, StringToBigIntHelper, bigint_literal};
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBaseTrustedFixedArray, TrustedFixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::hole::TheHole;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedMaybeObject, TaggedSmi};
use crate::src::objects::union::Union;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneMapU32F64, ZoneMapU32Smi, ZoneVector, ZoneVectorSmi};

/// A helper class for constructing constant arrays for the
/// interpreter. Each instance of this class is intended to be used to
/// generate exactly one FixedArray of constants via the to_fixed_array
/// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder {
    pub idx_slice: [*mut ConstantArraySlice; 3],
    pub constants_map: TemplateHashMapImplIsizeIsize,
    pub smi_map: ZoneMapU32Smi,
    pub smi_pairs: ZoneVectorSmi,
    pub heap_number_map: ZoneMapU32F64,
    pub async_iterator_symbol: i32,
    pub class_fields_symbol: i32,
    pub empty_object_boilerplate_description: i32,
    pub empty_array_boilerplate_description: i32,
    pub empty_fixed_array: i32,
    pub iterator_symbol: i32,
    pub interpreter_trampoline_symbol: i32,
    pub nan_value: i32,
}

impl ConstantArrayBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneMapU32F64::destroy(&raw mut (*this).heap_number_map);
        ZoneMapU32Smi::destroy(&raw mut (*this).smi_map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderEntry {
    pub handle: Handle<Object>,
    pub tag: EntryTag,
}

impl ConstantArrayBuilderEntry {
    #[inline(always)]
    pub unsafe fn smi(&self) -> *mut TaggedSmi { &raw const self.handle as *mut TaggedSmi }

    #[inline(always)]
    pub unsafe fn heap_number(&self) -> *mut f64 { &raw const self.handle as *mut f64 }

    #[inline(always)]
    pub unsafe fn raw_string(&self) -> *mut *const AstRawString { &raw const self.handle as *mut *const AstRawString }

    #[inline(always)]
    pub unsafe fn cons_string(&self) -> *mut *const AstConsString {
        &raw const self.handle as *mut *const AstConsString
    }

    #[inline(always)]
    pub unsafe fn bigint(&self) -> *mut AstBigInt { &raw const self.handle as *mut AstBigInt }

    #[inline(always)]
    pub unsafe fn scope(&self) -> *mut *const Scope { &raw const self.handle as *mut *const Scope }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryTag {
    Deferred,
    Handle,
    Smi,
    RawString,
    ConsString,
    HeapNumber,
    BigInt,
    Scope,
    UninitializedJumpTableSmi,
    JumpTableSmi,
    AsyncIteratorSymbol,
    ClassFieldsSymbol,
    EmptyObjectBoilerplateDescription,
    EmptyArrayBoilerplateDescription,
    EmptyFixedArray,
    IteratorSymbol,
    InterpreterTrampolineSymbol,
    NaN,
}

impl ConstantArrayBuilderEntry {
    #[inline]
    pub unsafe fn new(smi: TaggedSmi) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::Smi };
        *this.smi() = smi;
        this
    }

    #[inline]
    pub unsafe fn from_f64(heap_number: f64) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::HeapNumber };
        *this.heap_number() = heap_number;
        this
    }

    #[inline]
    pub unsafe fn from_ast_raw_string(raw_string: *const AstRawString) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::RawString };
        *this.raw_string() = raw_string;
        this
    }

    #[inline]
    pub unsafe fn from_ast_cons_string(cons_string: *const AstConsString) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::ConsString };
        *this.cons_string() = cons_string;
        this
    }

    #[inline]
    pub unsafe fn from_ast_bigint(bigint: AstBigInt) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::BigInt };
        *this.bigint() = bigint;
        this
    }

    #[inline]
    pub unsafe fn from_scope(scope: *const Scope) -> Self {
        let mut this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::Scope };
        *this.scope() = scope;
        this
    }

    #[inline]
    pub unsafe fn async_iterator_symbol() -> Self { Self::from_entry_tag(EntryTag::AsyncIteratorSymbol) }

    #[inline]
    pub unsafe fn class_fields_symbol() -> Self { Self::from_entry_tag(EntryTag::ClassFieldsSymbol) }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description() -> Self {
        Self::from_entry_tag(EntryTag::EmptyArrayBoilerplateDescription)
    }

    #[inline]
    pub unsafe fn empty_fixed_array() -> Self { Self::from_entry_tag(EntryTag::EmptyFixedArray) }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description() -> Self {
        Self::from_entry_tag(EntryTag::EmptyObjectBoilerplateDescription)
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol() -> Self {
        Self::from_entry_tag(EntryTag::InterpreterTrampolineSymbol)
    }

    #[inline]
    pub unsafe fn iterator_symbol() -> Self { Self::from_entry_tag(EntryTag::IteratorSymbol) }

    #[inline]
    pub unsafe fn nan() -> Self { Self::from_entry_tag(EntryTag::NaN) }

    #[inline]
    pub unsafe fn deferred() -> Self { Self::from_entry_tag(EntryTag::Deferred) }

    #[inline]
    pub unsafe fn uninitialized_jump_table_smi() -> Self { Self::from_entry_tag(EntryTag::UninitializedJumpTableSmi) }

    #[inline]
    pub unsafe fn is_deferred(self) -> bool { matches!(self.tag, EntryTag::Deferred) }

    #[inline]
    pub unsafe fn set_deferred(this: *mut Self, handle: Handle<Object>) {
        (*this).tag = EntryTag::Handle;
        (*this).handle = handle;
    }

    #[inline]
    pub unsafe fn set_jump_table_smi(this: *mut Self, smi: TaggedSmi) {
        (*this).tag = EntryTag::JumpTableSmi;
        *(*this).smi() = smi;
    }

    #[inline]
    pub unsafe fn from_entry_tag(tag: EntryTag) -> Self { Self { handle: rt::room!(Handle<Object>), tag } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArraySlice {
    pub start_index: usize,
    pub capacity: usize,
    pub reserved: usize,
    pub operand_size: OperandSize,
    pub constants: ZoneVector<ConstantArrayBuilderEntry>,
}

impl ConstantArraySlice {
    #[inline]
    pub unsafe fn available(this: *const Self) -> usize {
        Self::capacity(this).wrapping_sub(Self::reserved(this)).wrapping_sub(Self::size(this))
    }

    #[inline]
    pub unsafe fn reserved(this: *const Self) -> usize { (*this).reserved }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).capacity }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        ZoneVector::<ConstantArrayBuilderEntry>::size(&raw const (*this).constants)
    }

    #[inline]
    pub unsafe fn start_index(this: *const Self) -> usize { (*this).start_index }

    #[inline]
    pub unsafe fn max_index(this: *const Self) -> usize {
        (*this).start_index.wrapping_add(Self::capacity(this)).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn operand_size(this: *const Self) -> OperandSize { (*this).operand_size }
}

impl ConstantArrayBuilder {
    /// Capacity of the 8-bit operand slice.
    pub const _8_BIT_CAPACITY: usize = (1u32 << BITS_PER_BYTE) as usize;

    /// Capacity of the 16-bit operand slice.
    pub const _16_BIT_CAPACITY: usize = (1u32 << (2 * BITS_PER_BYTE)) as usize - Self::_8_BIT_CAPACITY;

    /// Capacity of the 32-bit operand slice.
    pub const _32_BIT_CAPACITY: usize = MAX_UINT32 as usize - Self::_16_BIT_CAPACITY - Self::_8_BIT_CAPACITY + 1;
}

impl rt::Destroy for ConstantArrayBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstantArrayBuilder) { ConstantArrayBuilder::destroy(this) }
}

impl ConstantArraySlice {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        start_index: usize,
        capacity: usize,
        operand_size: OperandSize,
    ) {
        (*this).start_index = start_index;
        (*this).capacity = capacity;
        (*this).reserved = 0;
        (*this).operand_size = operand_size;
        (*this).constants = ZoneVector::<ConstantArrayBuilderEntry>::new(zone);
    }

    pub unsafe fn reserve(this: *mut Self) { (*this).reserved = (*this).reserved.wrapping_add(1); }

    pub unsafe fn unreserve(this: *mut Self) { (*this).reserved = (*this).reserved.wrapping_sub(1); }

    pub unsafe fn allocate(this: *mut Self, entry: ConstantArrayBuilderEntry, count: usize) -> usize {
        let index = ZoneVector::<ConstantArrayBuilderEntry>::size(&raw const (*this).constants);
        for _ in 0..count {
            ZoneVector::<ConstantArrayBuilderEntry>::push_back(&raw mut (*this).constants, &raw const entry);
        }
        index.wrapping_add(Self::start_index(this))
    }

    pub unsafe fn at(this: *mut Self, index: usize) -> *mut ConstantArrayBuilderEntry {
        ZoneVector::<ConstantArrayBuilderEntry>::index(
            &raw mut (*this).constants,
            index.wrapping_sub(Self::start_index(this)),
        )
    }

    pub unsafe fn at_const(this: *const Self, index: usize) -> *const ConstantArrayBuilderEntry {
        ZoneVector::<ConstantArrayBuilderEntry>::index_const(
            &raw const (*this).constants,
            index.wrapping_sub(Self::start_index(this)),
        )
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        TemplateHashMapImplIsizeIsize::construct_with_initial_capacity(
            &raw mut (*this).constants_map,
            16,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            ZoneAllocationPolicy::with_zone(zone),
        );
        ZoneMapU32Smi::construct(&raw mut (*this).smi_map, zone);
        (*this).smi_pairs = ZoneVectorSmi::new(zone);
        ZoneMapU32F64::construct(&raw mut (*this).heap_number_map, zone);
        (*this).async_iterator_symbol = -1;
        (*this).class_fields_symbol = -1;
        (*this).empty_object_boilerplate_description = -1;
        (*this).empty_array_boilerplate_description = -1;
        (*this).empty_fixed_array = -1;
        (*this).iterator_symbol = -1;
        (*this).interpreter_trampoline_symbol = -1;
        (*this).nan_value = -1;
        (*this).idx_slice[0] = Zone::make_constant_array_slice(zone, zone, 0, Self::_8_BIT_CAPACITY, OperandSize::Byte);
        (*this).idx_slice[1] = Zone::make_constant_array_slice(
            zone,
            zone,
            Self::_8_BIT_CAPACITY,
            Self::_16_BIT_CAPACITY,
            OperandSize::Short,
        );
        (*this).idx_slice[2] = Zone::make_constant_array_slice(
            zone,
            zone,
            Self::_8_BIT_CAPACITY + Self::_16_BIT_CAPACITY,
            Self::_32_BIT_CAPACITY,
            OperandSize::Quad,
        );
    }

    /// Returns the number of elements in the array.
    pub unsafe fn size(this: *const Self) -> usize {
        let mut i: usize = arraysize!((*this).idx_slice);
        while i > 0 {
            i -= 1;
            let slice = *(&raw const (*this).idx_slice as *const *mut ConstantArraySlice).add(i);
            if ConstantArraySlice::size(slice) > 0 {
                return ConstantArraySlice::start_index(slice).wrapping_add(ConstantArraySlice::size(slice));
            }
        }
        ConstantArraySlice::size((*this).idx_slice[0])
    }

    pub unsafe fn index_to_slice(this: *const Self, index: usize) -> *mut ConstantArraySlice {
        for slice in rt::values_in(&raw const (*this).idx_slice) {
            if index <= ConstantArraySlice::max_index(slice) {
                return slice;
            }
        }
        unreachable!()
    }

    /// Returns the object, as a handle in |isolate|, that is in the constant pool
    /// array at index |index|. Returns null if there is no handle at this index.
    /// Only expected to be used in tests.
    pub unsafe fn at<IsolateT: Copy, T: Copy>(
        this: *const Self,
        index: usize,
        isolate: *mut IsolateT,
    ) -> MaybeHandle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: Handle_2<IsolateT, Smi>,
        FactoryBase<T>: EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + NewNumber
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: Factory<T> + BigintProcessor + RootsTable,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
    {
        let slice = Self::index_to_slice(this, index) as *const ConstantArraySlice;
        if index < ConstantArraySlice::start_index(slice).wrapping_add(ConstantArraySlice::size(slice)) {
            let entry = ConstantArraySlice::at_const(slice, index);
            if !(*entry).is_deferred() {
                return MaybeHandle::from_handle::<Object>(ConstantArrayBuilderEntry::to_handle::<IsolateT, T>(
                    entry, isolate,
                ));
            }
        }
        MaybeHandle::new()
    }

    /// Generate a fixed array of constant handles based on inserted objects.
    pub unsafe fn to_fixed_array<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> Handle<TrustedFixedArray>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        FactoryBase<T>: NewTrustedFixedArray
            + TheHoleValue
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + NewNumber
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: Factory<T> + BigintProcessor + RootsTable,
        TaggedSmi: Handle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
    {
        let array_len = Self::size(this) as u32;
        let fixed_array = <FactoryBase<T> as NewTrustedFixedArray>::new_trusted_fixed_array(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            array_len,
            AllocationType::Trusted,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            TaggedArrayBaseTrustedFixedArray::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                fixed_array.arrow().arrow() as *const TaggedArrayBaseTrustedFixedArray,
            )
            .base,
            TaggedMaybeObject::from_tagged::<TheHole>(
                <FactoryBase<T> as TheHoleValue>::the_hole_value(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>
                )
                .deref(),
            ),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(&raw mut (*this).idx_slice) {
            let slice = *at_1 as *const ConstantArraySlice;
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < ConstantArraySlice::size(slice) {
                let value = DirectHandle::<Object>::from_handle(ConstantArrayBuilderEntry::to_handle::<IsolateT, T>(
                    ConstantArraySlice::at_const(slice, ConstantArraySlice::start_index(slice).wrapping_add(i)),
                    isolate,
                ));
                TaggedArrayBaseTrustedFixedArray::set_value(
                    fixed_array.arrow().arrow() as *mut TaggedArrayBaseTrustedFixedArray,
                    array_index,
                    value.deref_object(),
                    DEFAULT_MODE,
                );
                array_index = array_index.wrapping_add(1);
                i += 1;
            }
            // Leave holes where reservations led to unused slots.
            let padding = ConstantArraySlice::capacity(slice).wrapping_sub(ConstantArraySlice::size(slice));
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        fixed_array
    }

    /// Insert an object into the constants array if it is not already present.
    /// Returns the array index associated with the object.
    pub unsafe fn insert(this: *mut Self, smi: TaggedSmi) -> usize {
        let entry = MapU32Smi::find(&raw mut (*this).smi_map.base, &raw const smi);
        if eq::<TaggedSmi, u32, TreeNodeU32Smi>(entry, MapU32Smi::end(&raw mut (*this).smi_map.base)) {
            return Self::allocate_reserved_entry(this, smi) as usize;
        }
        (*__map_iterator::<TreeIteratorU32Smi>::arrow(&raw const entry)).second as usize
    }

    pub unsafe fn insert_f64(this: *mut Self, number: f64) -> usize {
        if isnan_f64(number) {
            return Self::insert_nan(this);
        }
        let entry = MapU32F64::find(&raw mut (*this).heap_number_map.base, &raw const number);
        if eq::<f64, u32, TreeNodeU32F64>(entry, MapU32F64::end(&raw mut (*this).heap_number_map.base)) {
            let index = Self::allocate_index(this, ConstantArrayBuilderEntry::from_f64(number));
            *MapU32F64::index(&raw mut (*this).heap_number_map.base, &raw const number) = index;
            return index as usize;
        }
        (*__map_iterator::<TreeIteratorU32F64>::arrow(&raw const entry)).second as usize
    }

    pub unsafe fn insert_ast_raw_string(this: *mut Self, mut raw_string: *const AstRawString) -> usize {
        (*TemplateHashMapImplIsizeIsize::lookup_or_insert_with_value_func::<ConstantArrayBuilderInsertClosure, 0>(
            &raw mut (*this).constants_map,
            &(raw_string as usize as isize),
            AstRawString::hash(raw_string),
            &ConstantArrayBuilderInsertClosure { this_: this, raw_string: &raw mut raw_string },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderInsertClosure {
    pub this_: *mut ConstantArrayBuilder,
    pub raw_string: *mut *const AstRawString,
}

impl ConstantArrayBuilderInsertClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::allocate_index(
            (*this).this_,
            ConstantArrayBuilderEntry::from_ast_raw_string(*(*this).raw_string),
        )
    }
}

impl Call_2<u32> for ConstantArrayBuilderInsertClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u32 { ConstantArrayBuilderInsertClosure::call(this) }
}

impl ConstantArrayBuilder {
    pub unsafe fn insert_ast_cons_string(this: *mut Self, mut cons_string: *const AstConsString) -> usize {
        let last = AstConsString::last(cons_string);
        let hash: u32 = if last.is_null() { 0 } else { AstRawString::hash(last) };
        (*TemplateHashMapImplIsizeIsize::lookup_or_insert_with_value_func::<ConstantArrayBuilderInsertClosure_2, 0>(
            &raw mut (*this).constants_map,
            &(cons_string as usize as isize),
            hash,
            &ConstantArrayBuilderInsertClosure_2 { this_: this, cons_string: &raw mut cons_string },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderInsertClosure_2 {
    pub this_: *mut ConstantArrayBuilder,
    pub cons_string: *mut *const AstConsString,
}

impl ConstantArrayBuilderInsertClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::allocate_index(
            (*this).this_,
            ConstantArrayBuilderEntry::from_ast_cons_string(*(*this).cons_string),
        )
    }
}

impl Call_2<u32> for ConstantArrayBuilderInsertClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u32 { ConstantArrayBuilderInsertClosure_2::call(this) }
}

impl ConstantArrayBuilder {
    pub unsafe fn insert_ast_bigint(this: *mut Self, mut bigint: AstBigInt) -> usize {
        (*TemplateHashMapImplIsizeIsize::lookup_or_insert_with_value_func::<ConstantArrayBuilderInsertClosure_3, 0>(
            &raw mut (*this).constants_map,
            &(bigint.c_str() as usize as isize),
            hash_value_v_const::<i8>(bigint.c_str()) as u32,
            &ConstantArrayBuilderInsertClosure_3 { this_: this, bigint: &raw mut bigint },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderInsertClosure_3 {
    pub this_: *mut ConstantArrayBuilder,
    pub bigint: *mut AstBigInt,
}

impl ConstantArrayBuilderInsertClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::allocate_index((*this).this_, ConstantArrayBuilderEntry::from_ast_bigint(*(*this).bigint))
    }
}

impl Call_2<u32> for ConstantArrayBuilderInsertClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u32 { ConstantArrayBuilderInsertClosure_3::call(this) }
}

impl ConstantArrayBuilder {
    pub unsafe fn insert_scope(this: *mut Self, mut scope: *const Scope) -> usize {
        (*TemplateHashMapImplIsizeIsize::lookup_or_insert_with_value_func::<ConstantArrayBuilderInsertClosure_4, 0>(
            &raw mut (*this).constants_map,
            &(scope as usize as isize),
            hash_value_v_const::<Scope>(scope) as u32,
            &ConstantArrayBuilderInsertClosure_4 { this_: this, scope: &raw mut scope },
        ))
        .value as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilderInsertClosure_4 {
    pub this_: *mut ConstantArrayBuilder,
    pub scope: *mut *const Scope,
}

impl ConstantArrayBuilderInsertClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        ConstantArrayBuilder::allocate_index((*this).this_, ConstantArrayBuilderEntry::from_scope(*(*this).scope))
    }
}

impl Call_2<u32> for ConstantArrayBuilderInsertClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> u32 { ConstantArrayBuilderInsertClosure_4::call(this) }
}

impl ConstantArrayBuilder {
    pub unsafe fn insert_async_iterator_symbol(this: *mut Self) -> usize {
        if (*this).async_iterator_symbol < 0 {
            (*this).async_iterator_symbol =
                Self::allocate_index(this, ConstantArrayBuilderEntry::async_iterator_symbol()) as i32;
        }
        (*this).async_iterator_symbol as usize
    }

    pub unsafe fn insert_class_fields_symbol(this: *mut Self) -> usize {
        if (*this).class_fields_symbol < 0 {
            (*this).class_fields_symbol =
                Self::allocate_index(this, ConstantArrayBuilderEntry::class_fields_symbol()) as i32;
        }
        (*this).class_fields_symbol as usize
    }

    pub unsafe fn insert_empty_array_boilerplate_description(this: *mut Self) -> usize {
        if (*this).empty_array_boilerplate_description < 0 {
            (*this).empty_array_boilerplate_description =
                Self::allocate_index(this, ConstantArrayBuilderEntry::empty_array_boilerplate_description()) as i32;
        }
        (*this).empty_array_boilerplate_description as usize
    }

    pub unsafe fn insert_empty_fixed_array(this: *mut Self) -> usize {
        if (*this).empty_fixed_array < 0 {
            (*this).empty_fixed_array =
                Self::allocate_index(this, ConstantArrayBuilderEntry::empty_fixed_array()) as i32;
        }
        (*this).empty_fixed_array as usize
    }

    pub unsafe fn insert_empty_object_boilerplate_description(this: *mut Self) -> usize {
        if (*this).empty_object_boilerplate_description < 0 {
            (*this).empty_object_boilerplate_description =
                Self::allocate_index(this, ConstantArrayBuilderEntry::empty_object_boilerplate_description()) as i32;
        }
        (*this).empty_object_boilerplate_description as usize
    }

    pub unsafe fn insert_interpreter_trampoline_symbol(this: *mut Self) -> usize {
        if (*this).interpreter_trampoline_symbol < 0 {
            (*this).interpreter_trampoline_symbol =
                Self::allocate_index(this, ConstantArrayBuilderEntry::interpreter_trampoline_symbol()) as i32;
        }
        (*this).interpreter_trampoline_symbol as usize
    }

    pub unsafe fn insert_iterator_symbol(this: *mut Self) -> usize {
        if (*this).iterator_symbol < 0 {
            (*this).iterator_symbol = Self::allocate_index(this, ConstantArrayBuilderEntry::iterator_symbol()) as i32;
        }
        (*this).iterator_symbol as usize
    }

    pub unsafe fn insert_nan(this: *mut Self) -> usize {
        if (*this).nan_value < 0 {
            (*this).nan_value = Self::allocate_index(this, ConstantArrayBuilderEntry::nan()) as i32;
        }
        (*this).nan_value as usize
    }

    pub unsafe fn allocate_index(this: *mut Self, entry: ConstantArrayBuilderEntry) -> u32 {
        Self::allocate_index_array(this, entry, 1)
    }

    pub unsafe fn allocate_index_array(this: *mut Self, entry: ConstantArrayBuilderEntry, count: usize) -> u32 {
        let mut i: usize = 0;
        while i < arraysize!((*this).idx_slice) {
            if ConstantArraySlice::available(*(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i))
                >= count
            {
                return ConstantArraySlice::allocate(
                    *(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i),
                    entry,
                    count,
                ) as u32;
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn operand_size_to_slice(this: *const Self, operand_size: OperandSize) -> *mut ConstantArraySlice {
        let slice: *mut ConstantArraySlice = match operand_size {
            OperandSize::None => unreachable!(),
            OperandSize::Byte => (*this).idx_slice[0],
            OperandSize::Short => (*this).idx_slice[1],
            OperandSize::Quad => (*this).idx_slice[2],
        };
        slice
    }

    /// Inserts an empty entry and returns the array index associated with the
    /// reservation. The entry's handle value can be inserted by calling
    /// set_deferred_at().
    pub unsafe fn insert_deferred(this: *mut Self) -> usize {
        Self::allocate_index(this, ConstantArrayBuilderEntry::deferred()) as usize
    }

    /// Inserts |size| consecutive empty entries and returns the array index
    /// associated with the first reservation. Each entry's Smi value can be
    /// inserted by calling set_jump_table_smi().
    pub unsafe fn insert_jump_table(this: *mut Self, size: usize) -> usize {
        Self::allocate_index_array(this, ConstantArrayBuilderEntry::uninitialized_jump_table_smi(), size) as usize
    }

    /// Sets the deferred value at |index| to |object|.
    pub unsafe fn set_deferred_at(this: *mut Self, index: usize, object: Handle<Object>) {
        let slice = Self::index_to_slice(this, index);
        ConstantArrayBuilderEntry::set_deferred(ConstantArraySlice::at(slice, index), object);
    }

    /// Sets the jump table entry at |index| to |smi|. Note that |index| is the
    /// constant pool index, not the switch case value.
    pub unsafe fn set_jump_table_smi(this: *mut Self, index: usize, mut smi: TaggedSmi) {
        let slice = Self::index_to_slice(this, index);
        // Allow others to reuse these Smis, but insert using emplace to avoid
        // overwriting existing values in the Smi map (which may have a smaller
        // operand size).
        MapU32Smi::emplace::<*mut TaggedSmi, *mut u32, *mut TaggedSmi, u32, (), ()>(
            &raw mut (*this).smi_map.base,
            &raw mut smi,
            &mut (index as u32),
        );
        ConstantArrayBuilderEntry::set_jump_table_smi(ConstantArraySlice::at(slice, index), smi);
    }

    /// Creates a reserved entry in the constant pool and returns
    /// the size of the operand that'll be required to hold the entry
    /// when committed.
    pub unsafe fn create_reserved_entry(this: *mut Self, minimum_operand_size: OperandSize) -> OperandSize {
        let mut i: usize = 0;
        while i < arraysize!((*this).idx_slice) {
            if ConstantArraySlice::available(*(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i)) > 0
                && ConstantArraySlice::operand_size(
                    *(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i),
                ) as u8
                    >= minimum_operand_size as u8
            {
                ConstantArraySlice::reserve(*(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i));
                return ConstantArraySlice::operand_size(
                    *(&raw mut (*this).idx_slice as *mut *mut ConstantArraySlice).add(i),
                );
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn allocate_reserved_entry(this: *mut Self, value: TaggedSmi) -> u32 {
        let index = Self::allocate_index(this, ConstantArrayBuilderEntry::new(value));
        *MapU32Smi::index(&raw mut (*this).smi_map.base, &raw const value) = index;
        index
    }

    /// Commit reserved entry and returns the constant pool index for the
    /// SMI value.
    pub unsafe fn commit_reserved_entry(this: *mut Self, operand_size: OperandSize, value: TaggedSmi) -> usize {
        Self::discard_reserved_entry(this, operand_size);
        let entry = MapU32Smi::find(&raw mut (*this).smi_map.base, &raw const value);
        let mut index: usize;
        if eq::<TaggedSmi, u32, TreeNodeU32Smi>(entry, MapU32Smi::end(&raw mut (*this).smi_map.base)) {
            index = Self::allocate_reserved_entry(this, value) as usize;
        } else {
            let slice = Self::operand_size_to_slice(this, operand_size);
            index = (*__map_iterator::<TreeIteratorU32Smi>::arrow(&raw const entry)).second as usize;
            if index > ConstantArraySlice::max_index(slice) {
                // The object is already in the constant array, but may have an
                // index too big for the reserved operand_size. So, duplicate
                // entry with the smaller operand size.
                index = Self::allocate_reserved_entry(this, value) as usize;
            }
        }
        index
    }

    /// Discards constant pool reservation.
    pub unsafe fn discard_reserved_entry(this: *mut Self, operand_size: OperandSize) {
        ConstantArraySlice::unreserve(Self::operand_size_to_slice(this, operand_size));
    }
}

impl ConstantArrayBuilderEntry {
    pub unsafe fn to_handle<IsolateT: Copy, T: Copy>(this: *const Self, isolate: *mut IsolateT) -> Handle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: Handle_2<IsolateT, Smi>,
        FactoryBase<T>: EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + NewNumber
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: Factory<T> + BigintProcessor + RootsTable,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
    {
        match (*this).tag {
            EntryTag::Deferred => {
                // We shouldn't have any deferred entries by now.
                unreachable!()
            }
            EntryTag::Handle => (*this).handle,
            EntryTag::Smi | EntryTag::JumpTableSmi => {
                Handle::<Object>::from_handle::<Smi>(<TaggedSmi as Handle_2<IsolateT, Smi>>::handle(
                    *(*this).smi(),
                    isolate,
                ))
            }
            EntryTag::UninitializedJumpTableSmi => unreachable!(),
            EntryTag::RawString => {
                Handle::<Object>::from_handle::<InternalizedString>(AstRawString::string(*(*this).raw_string()))
            }
            EntryTag::ConsString => Handle::<Object>::from_handle::<String>(
                AstConsString::allocate_flat::<IsolateT, T>(*(*this).cons_string(), isolate),
            ),
            EntryTag::HeapNumber => {
                Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(<FactoryBase<T> as NewNumber>::new_number(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    *(*this).heap_number(),
                ))
            }
            EntryTag::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                Handle::<Object>::from_handle::<BigInt>(
                    bigint_literal::<IsolateT, T>(isolate, (*(*this).bigint()).c_str()).to_handle_checked(),
                )
            }
            EntryTag::Scope => Handle::<Object>::from_handle::<ScopeInfo>(Scope::scope_info(*(*this).scope())),
            EntryTag::AsyncIteratorSymbol => {
                Handle::<Object>::from_handle::<Symbol>(FactoryBase::<T>::async_iterator_symbol::<IsolateT>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            EntryTag::ClassFieldsSymbol => {
                Handle::<Object>::from_handle::<Symbol>(FactoryBase::<T>::class_fields_symbol::<IsolateT>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            EntryTag::EmptyObjectBoilerplateDescription => {
                Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(
                    FactoryBase::<T>::empty_object_boilerplate_description::<IsolateT>(
                        <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    ),
                )
            }
            EntryTag::EmptyArrayBoilerplateDescription => Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(
                FactoryBase::<T>::empty_array_boilerplate_description::<IsolateT>(<IsolateT as Factory<T>>::factory(
                    isolate,
                )
                    as *mut FactoryBase<T>),
            ),
            EntryTag::EmptyFixedArray => {
                Handle::<Object>::from_handle::<FixedArray>(<FactoryBase<T> as EmptyFixedArray>::empty_fixed_array(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            EntryTag::IteratorSymbol => {
                Handle::<Object>::from_handle::<Symbol>(<FactoryBase<T> as IteratorSymbol>::iterator_symbol(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            EntryTag::InterpreterTrampolineSymbol => {
                Handle::<Object>::from_handle::<Symbol>(FactoryBase::<T>::interpreter_trampoline_symbol::<IsolateT>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            EntryTag::NaN => Handle::<Object>::from_handle::<HeapNumber>(<FactoryBase<T> as NanValue>::nan_value(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            )),
        }
    }
}

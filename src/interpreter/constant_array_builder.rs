// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/constant-array-builder.cc, src/interpreter/constant-array-builder.h

use crate::lib::functional::less;
use crate::lib::map::eq;
use crate::lib::math::isnan_f64;
use crate::lib::utility::pair;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::base::hashing::hash_value_value;
use crate::src::base::hashmap::{KeyEqualityMatcher, TemplateHashMapImplIsizeIsize};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, MAX_UINT32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle, handle_local_isolate};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::numbers::conversions::{bigint_literal_isolate, bigint_literal_local_isolate};
use crate::src::objects::fixed_array::{DEFAULT_MODE, TrustedFixedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{TaggedSmi, TaggedUnion};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneMap, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

/// A helper class for constructing constant arrays for the
/// interpreter. Each instance of this class is intended to be used to
/// generate exactly one FixedArray of constants via the to_fixed_array
/// method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantArrayBuilder {
    pub idx_slice: [Ptr<ConstantArraySlice>; 3],
    pub constants_map: TemplateHashMapImplIsizeIsize,
    pub smi_map: ZoneMap<TaggedSmi, u32, less<TaggedSmi>>,
    pub smi_pairs: ZoneVector<pair<TaggedSmi, u32>>,
    pub heap_number_map: ZoneMap<f64, u32, less<f64>>,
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
    pub unsafe fn destroy(&self) {
        self.heap_number_map.destroy();
        self.smi_map.destroy();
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
    pub unsafe fn smi(&self) -> Ptr<TaggedSmi> { Ptr::new(&raw const self.handle as *mut TaggedSmi) }

    #[inline(always)]
    pub unsafe fn heap_number(&self) -> Ptr<f64> { Ptr::new(&raw const self.handle as *mut f64) }

    #[inline(always)]
    pub unsafe fn raw_string(&self) -> Ptr<Ptr<AstRawString>> {
        Ptr::new(&raw const self.handle as *mut Ptr<AstRawString>)
    }

    #[inline(always)]
    pub unsafe fn cons_string(&self) -> Ptr<Ptr<AstConsString>> {
        Ptr::new(&raw const self.handle as *mut Ptr<AstConsString>)
    }

    #[inline(always)]
    pub unsafe fn bigint(&self) -> Ptr<AstBigInt> { Ptr::new(&raw const self.handle as *mut AstBigInt) }

    #[inline(always)]
    pub unsafe fn scope(&self) -> Ptr<Ptr<Scope>> { Ptr::new(&raw const self.handle as *mut Ptr<Scope>) }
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
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::Smi };
        *this.smi().m() = smi;
        this
    }

    #[inline]
    pub unsafe fn from_f64(heap_number: f64) -> Self {
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::HeapNumber };
        *this.heap_number().m() = heap_number;
        this
    }

    #[inline]
    pub unsafe fn from_ast_raw_string(raw_string: Ptr<AstRawString>) -> Self {
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::RawString };
        *this.raw_string().m() = raw_string;
        this
    }

    #[inline]
    pub unsafe fn from_ast_cons_string(cons_string: Ptr<AstConsString>) -> Self {
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::ConsString };
        *this.cons_string().m() = cons_string;
        this
    }

    #[inline]
    pub unsafe fn from_ast_bigint(bigint: AstBigInt) -> Self {
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::BigInt };
        *this.bigint().m() = bigint;
        this
    }

    #[inline]
    pub unsafe fn from_scope(scope: Ptr<Scope>) -> Self {
        let this = Self { handle: rt::room!(Handle<Object>), tag: EntryTag::Scope };
        *this.scope().m() = scope;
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
    pub unsafe fn set_deferred(&self, handle: Handle<Object>) {
        rt::dcheck!(matches!(self.tag, EntryTag::Deferred));
        self.m().tag = EntryTag::Handle;
        self.m().handle = handle;
    }

    #[inline]
    pub unsafe fn set_jump_table_smi(&self, smi: TaggedSmi) {
        rt::dcheck!(matches!(self.tag, EntryTag::UninitializedJumpTableSmi));
        self.m().tag = EntryTag::JumpTableSmi;
        *self.smi().m() = smi;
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
    pub unsafe fn available(&self) -> usize { self.capacity().wrapping_sub(self.reserved()).wrapping_sub(self.size()) }

    #[inline]
    pub unsafe fn reserved(&self) -> usize { self.reserved }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.capacity }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.constants.size() }

    #[inline]
    pub unsafe fn start_index(&self) -> usize { self.start_index }

    #[inline]
    pub unsafe fn max_index(&self) -> usize { self.start_index.wrapping_add(self.capacity()).wrapping_sub(1) }

    #[inline]
    pub unsafe fn operand_size(&self) -> OperandSize { self.operand_size }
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
    unsafe fn destroy(this: *mut ConstantArrayBuilder) { ConstantArrayBuilder::destroy(&*this) }
}

impl ConstantArraySlice {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, start_index: usize, capacity: usize, operand_size: OperandSize) {
        self.m().start_index = start_index;
        self.m().capacity = capacity;
        self.m().reserved = 0;
        self.m().operand_size = operand_size;
        self.m().constants = ZoneVector::<ConstantArrayBuilderEntry>::new(zone);
    }

    pub unsafe fn reserve(&self) {
        rt::dcheck!(self.available() > 0);
        self.m().reserved = self.reserved.wrapping_add(1);
        // DCHECK_LE(reserved, capacity() - constants.size());
    }

    pub unsafe fn unreserve(&self) {
        rt::dcheck!(self.reserved > 0);
        self.m().reserved = self.reserved.wrapping_sub(1);
    }

    pub unsafe fn allocate(&self, entry: ConstantArrayBuilderEntry, count: usize) -> usize {
        rt::dcheck!(self.available() >= count);
        let index = self.constants.size();
        rt::dcheck!(index < self.capacity());
        for _ in 0..count {
            self.constants.push_back_copy(entry.p());
        }
        index.wrapping_add(self.start_index())
    }

    // DCHECK_GE(index, start_index());
    // DCHECK_LT(index, start_index() + size());
    pub unsafe fn at_mut(&self, index: usize) -> Ptr<ConstantArrayBuilderEntry> {
        self.constants.index_mut(index.wrapping_sub(self.start_index()))
    }

    // DCHECK_GE(index, start_index());
    // DCHECK_LT(index, start_index() + size());
    pub unsafe fn at(&self, index: usize) -> Ptr<ConstantArrayBuilderEntry> {
        self.constants.index(index.wrapping_sub(self.start_index()))
    }
}

impl ConstantArrayBuilder {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.constants_map.construct_with_initial_capacity(
            16,
            rt::zeroed!(KeyEqualityMatcher<isize>),
            ZoneAllocationPolicy::with_zone(zone),
        );
        self.smi_map.construct(zone);
        self.m().smi_pairs = ZoneVector::<pair<TaggedSmi, u32>>::new(zone);
        self.heap_number_map.construct(zone);
        self.m().async_iterator_symbol = -1;
        self.m().class_fields_symbol = -1;
        self.m().empty_object_boilerplate_description = -1;
        self.m().empty_array_boilerplate_description = -1;
        self.m().empty_fixed_array = -1;
        self.m().iterator_symbol = -1;
        self.m().interpreter_trampoline_symbol = -1;
        self.m().nan_value = -1;
        self.m().idx_slice[0] = zone.make_constant_array_slice(zone, 0, Self::_8_BIT_CAPACITY, OperandSize::Byte);
        self.m().idx_slice[1] =
            zone.make_constant_array_slice(zone, Self::_8_BIT_CAPACITY, Self::_16_BIT_CAPACITY, OperandSize::Short);
        self.m().idx_slice[2] = zone.make_constant_array_slice(
            zone,
            Self::_8_BIT_CAPACITY + Self::_16_BIT_CAPACITY,
            Self::_32_BIT_CAPACITY,
            OperandSize::Quad,
        );
    }

    /// Returns the number of elements in the array.
    pub unsafe fn size(&self) -> usize {
        let mut i: usize = arraysize!(self.idx_slice);
        while i > 0 {
            i -= 1;
            let slice = *self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i);
            if slice.size() > 0 {
                return slice.start_index().wrapping_add(slice.size());
            }
        }
        self.idx_slice[0].size()
    }

    pub unsafe fn index_to_slice(&self, index: usize) -> Ptr<ConstantArraySlice> {
        for slice in rt::values_in(self.idx_slice.p()) {
            if index <= slice.max_index() {
                return slice;
            }
        }
        unreachable!()
    }

    /// Returns the object, as a handle in |isolate|, that is in the constant pool
    /// array at index |index|. Returns null if there is no handle at this index.
    /// Only expected to be used in tests.
    pub unsafe fn at<IsolateT: Copy>(&self, index: usize, isolate: Ptr<IsolateT>) -> MaybeHandle<Object>
    where
        ConstantArrayBuilderEntry: ToHandle<IsolateT>,
    {
        let slice = self.index_to_slice(index);
        // DCHECK_LT(index, slice->capacity());
        if index < slice.start_index().wrapping_add(slice.size()) {
            let entry = slice.at(index);
            if !entry.is_deferred() {
                return MaybeHandle::from_handle_2(<ConstantArrayBuilderEntry as ToHandle<IsolateT>>::to_handle(
                    &entry, isolate,
                ));
            }
        }
        MaybeHandle::new()
    }
}

pub trait ToHandle<IsolateT>: Sized {
    unsafe fn to_handle(&self, isolate: Ptr<IsolateT>) -> Handle<Object>;
}

impl ConstantArrayBuilder {
    /// Generate a fixed array of constant handles based on inserted objects.
    pub unsafe fn to_fixed_array_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<TrustedFixedArray> {
        let array_len = self.size() as u32;
        let fixed_array = isolate.factory().new_trusted_fixed_array(array_len, AllocationType::Trusted);
        memset_tagged_slot_base(
            fixed_array.raw_field_of_first_element().base,
            TaggedUnion::from_tagged(isolate.factory().the_hole_value().deref()),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(self.idx_slice.p()) {
            let slice = *at_1;
            // DCHECK_EQ(slice->reserved(), 0);
            // DCHECK(array_index == 0 || base::bits::is_power_of_two(array_index));
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < slice.size() {
                let value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    slice.at(slice.start_index().wrapping_add(i)).to_handle_isolate(isolate),
                );
                fixed_array.set_value(array_index, value.deref_object(), DEFAULT_MODE);
                array_index = array_index.wrapping_add(1);
                i += 1;
            }
            // Leave holes where reservations led to unused slots.
            let padding = slice.capacity().wrapping_sub(slice.size());
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        // DCHECK_GE(array_index, array_len);
        fixed_array
    }

    pub unsafe fn to_fixed_array_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<TrustedFixedArray> {
        let array_len = self.size() as u32;
        let fixed_array = isolate.factory().new_trusted_fixed_array(array_len, AllocationType::Trusted);
        memset_tagged_slot_base(
            fixed_array.raw_field_of_first_element().base,
            TaggedUnion::from_tagged(isolate.factory().the_hole_value().deref()),
            array_len as usize,
        );
        let mut array_index: u32 = 0;
        for at_1 in rt::each_in(self.idx_slice.p()) {
            let slice = *at_1;
            // DCHECK_EQ(slice->reserved(), 0);
            // DCHECK(array_index == 0 || base::bits::is_power_of_two(array_index));
            // Copy objects from slice into array.
            let mut i: usize = 0;
            while i < slice.size() {
                let value = DirectHandle::<Object, Handle<Object>>::from_handle(
                    slice.at(slice.start_index().wrapping_add(i)).to_handle_local_isolate(isolate),
                );
                fixed_array.set_value(array_index, value.deref_object(), DEFAULT_MODE);
                array_index = array_index.wrapping_add(1);
                i += 1;
            }
            // Leave holes where reservations led to unused slots.
            let padding = slice.capacity().wrapping_sub(slice.size());
            if array_len.wrapping_sub(array_index) as usize <= padding {
                break;
            }
            array_index = array_index.wrapping_add(padding as u32);
        }
        // DCHECK_GE(array_index, array_len);
        fixed_array
    }

    /// Insert an object into the constants array if it is not already present.
    /// Returns the array index associated with the object.
    pub unsafe fn insert(&self, smi: TaggedSmi) -> usize {
        let entry = self.smi_map.find_mut(smi.p());
        if eq(entry, self.smi_map.end_mut()) {
            return self.allocate_reserved_entry(smi) as usize;
        }
        entry.arrow().second as usize
    }

    pub unsafe fn insert_f64(&self, number: f64) -> usize {
        if isnan_f64(number) {
            return self.insert_nan();
        }
        let entry = self.heap_number_map.find_mut(number.p());
        if eq(entry, self.heap_number_map.end_mut()) {
            let index = self.allocate_index(ConstantArrayBuilderEntry::from_f64(number));
            *self.heap_number_map.index_copy(number.p()).m() = index;
            return index as usize;
        }
        entry.arrow().second as usize
    }

    pub unsafe fn insert_ast_raw_string(&self, raw_string: Ptr<AstRawString>) -> usize {
        self.constants_map
            .lookup_or_insert_with_value_func::<u32, 0>(
                Ptr::to(&mut (raw_string.raw() as usize as isize)),
                raw_string.hash(),
                move || self.allocate_index(ConstantArrayBuilderEntry::from_ast_raw_string(raw_string)),
            )
            .value as usize
    }

    pub unsafe fn insert_ast_cons_string(&self, cons_string: Ptr<AstConsString>) -> usize {
        let last = cons_string.last();
        let hash: u32 = if last.is_null() { 0 } else { last.hash() };
        self.constants_map
            .lookup_or_insert_with_value_func::<u32, 0>(
                Ptr::to(&mut (cons_string.raw() as usize as isize)),
                hash,
                move || self.allocate_index(ConstantArrayBuilderEntry::from_ast_cons_string(cons_string)),
            )
            .value as usize
    }

    pub unsafe fn insert_ast_bigint(&self, bigint: AstBigInt) -> usize {
        self.constants_map
            .lookup_or_insert_with_value_func::<u32, 0>(
                Ptr::to(&mut (bigint.c_str().raw() as usize as isize)),
                hash_value_value(bigint.c_str()) as u32,
                move || self.allocate_index(ConstantArrayBuilderEntry::from_ast_bigint(bigint)),
            )
            .value as usize
    }

    pub unsafe fn insert_scope(&self, scope: Ptr<Scope>) -> usize {
        self.constants_map
            .lookup_or_insert_with_value_func::<u32, 0>(
                Ptr::to(&mut (scope.raw() as usize as isize)),
                hash_value_value(scope) as u32,
                move || self.allocate_index(ConstantArrayBuilderEntry::from_scope(scope)),
            )
            .value as usize
    }

    pub unsafe fn insert_async_iterator_symbol(&self) -> usize {
        if self.async_iterator_symbol < 0 {
            self.m().async_iterator_symbol =
                self.allocate_index(ConstantArrayBuilderEntry::async_iterator_symbol()) as i32;
        }
        self.async_iterator_symbol as usize
    }

    pub unsafe fn insert_class_fields_symbol(&self) -> usize {
        if self.class_fields_symbol < 0 {
            self.m().class_fields_symbol = self.allocate_index(ConstantArrayBuilderEntry::class_fields_symbol()) as i32;
        }
        self.class_fields_symbol as usize
    }

    pub unsafe fn insert_empty_array_boilerplate_description(&self) -> usize {
        if self.empty_array_boilerplate_description < 0 {
            self.m().empty_array_boilerplate_description =
                self.allocate_index(ConstantArrayBuilderEntry::empty_array_boilerplate_description()) as i32;
        }
        self.empty_array_boilerplate_description as usize
    }

    pub unsafe fn insert_empty_fixed_array(&self) -> usize {
        if self.empty_fixed_array < 0 {
            self.m().empty_fixed_array = self.allocate_index(ConstantArrayBuilderEntry::empty_fixed_array()) as i32;
        }
        self.empty_fixed_array as usize
    }

    pub unsafe fn insert_empty_object_boilerplate_description(&self) -> usize {
        if self.empty_object_boilerplate_description < 0 {
            self.m().empty_object_boilerplate_description =
                self.allocate_index(ConstantArrayBuilderEntry::empty_object_boilerplate_description()) as i32;
        }
        self.empty_object_boilerplate_description as usize
    }

    pub unsafe fn insert_interpreter_trampoline_symbol(&self) -> usize {
        if self.interpreter_trampoline_symbol < 0 {
            self.m().interpreter_trampoline_symbol =
                self.allocate_index(ConstantArrayBuilderEntry::interpreter_trampoline_symbol()) as i32;
        }
        self.interpreter_trampoline_symbol as usize
    }

    pub unsafe fn insert_iterator_symbol(&self) -> usize {
        if self.iterator_symbol < 0 {
            self.m().iterator_symbol = self.allocate_index(ConstantArrayBuilderEntry::iterator_symbol()) as i32;
        }
        self.iterator_symbol as usize
    }

    pub unsafe fn insert_nan(&self) -> usize {
        if self.nan_value < 0 {
            self.m().nan_value = self.allocate_index(ConstantArrayBuilderEntry::nan()) as i32;
        }
        self.nan_value as usize
    }

    pub unsafe fn allocate_index(&self, entry: ConstantArrayBuilderEntry) -> u32 { self.allocate_index_array(entry, 1) }

    pub unsafe fn allocate_index_array(&self, entry: ConstantArrayBuilderEntry, count: usize) -> u32 {
        let mut i: usize = 0;
        while i < arraysize!(self.idx_slice) {
            if (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).available() >= count {
                return (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).allocate(entry, count) as u32;
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn operand_size_to_slice(&self, operand_size: OperandSize) -> Ptr<ConstantArraySlice> {
        let slice: Ptr<ConstantArraySlice> = match operand_size {
            OperandSize::None => unreachable!(),
            OperandSize::Byte => self.idx_slice[0],
            OperandSize::Short => self.idx_slice[1],
            OperandSize::Quad => self.idx_slice[2],
        };
        rt::dcheck!(slice.operand_size() == operand_size);
        slice
    }

    /// Inserts an empty entry and returns the array index associated with the
    /// reservation. The entry's handle value can be inserted by calling
    /// set_deferred_at().
    pub unsafe fn insert_deferred(&self) -> usize {
        self.allocate_index(ConstantArrayBuilderEntry::deferred()) as usize
    }

    /// Inserts |size| consecutive empty entries and returns the array index
    /// associated with the first reservation. Each entry's Smi value can be
    /// inserted by calling set_jump_table_smi().
    pub unsafe fn insert_jump_table(&self, size: usize) -> usize {
        self.allocate_index_array(ConstantArrayBuilderEntry::uninitialized_jump_table_smi(), size) as usize
    }

    /// Sets the deferred value at |index| to |object|.
    pub unsafe fn set_deferred_at(&self, index: usize, object: Handle<Object>) {
        let slice = self.index_to_slice(index);
        slice.at_mut(index).set_deferred(object);
    }

    /// Sets the jump table entry at |index| to |smi|. Note that |index| is the
    /// constant pool index, not the switch case value.
    pub unsafe fn set_jump_table_smi(&self, index: usize, mut smi: TaggedSmi) {
        let slice = self.index_to_slice(index);
        // Allow others to reuse these Smis, but insert using emplace to avoid
        // overwriting existing values in the Smi map (which may have a smaller
        // operand size).
        self.smi_map.emplace_ref_move(smi.p(), Ptr::to(&mut (index as u32)));
        slice.at_mut(index).set_jump_table_smi(smi);
    }

    /// Creates a reserved entry in the constant pool and returns
    /// the size of the operand that'll be required to hold the entry
    /// when committed.
    pub unsafe fn create_reserved_entry(&self, minimum_operand_size: OperandSize) -> OperandSize {
        let mut i: usize = 0;
        while i < arraysize!(self.idx_slice) {
            if (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).available() > 0
                && (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).operand_size() as u8
                    >= minimum_operand_size as u8
            {
                (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).reserve();
                return (*self.idx_slice.p().cast::<Ptr<ConstantArraySlice>>().add(i)).operand_size();
            }
            i += 1;
        }
        unreachable!()
    }

    pub unsafe fn allocate_reserved_entry(&self, value: TaggedSmi) -> u32 {
        let index = self.allocate_index(ConstantArrayBuilderEntry::new(value));
        *self.smi_map.index_copy(value.p()).m() = index;
        index
    }

    /// Commit reserved entry and returns the constant pool index for the
    /// SMI value.
    pub unsafe fn commit_reserved_entry(&self, operand_size: OperandSize, value: TaggedSmi) -> usize {
        self.discard_reserved_entry(operand_size);
        let entry = self.smi_map.find_mut(value.p());
        let mut index: usize;
        if eq(entry, self.smi_map.end_mut()) {
            index = self.allocate_reserved_entry(value) as usize;
        } else {
            let slice = self.operand_size_to_slice(operand_size);
            index = entry.arrow().second as usize;
            if index > slice.max_index() {
                // The object is already in the constant array, but may have an
                // index too big for the reserved operand_size. So, duplicate
                // entry with the smaller operand size.
                index = self.allocate_reserved_entry(value) as usize;
            }
            rt::dcheck!(index <= slice.max_index());
        }
        index
    }

    /// Discards constant pool reservation.
    pub unsafe fn discard_reserved_entry(&self, operand_size: OperandSize) {
        self.operand_size_to_slice(operand_size).unreserve();
    }
}

impl ConstantArrayBuilderEntry {
    pub unsafe fn to_handle_isolate(&self, isolate: Ptr<Isolate>) -> Handle<Object> {
        match self.tag {
            EntryTag::Deferred => {
                // We shouldn't have any deferred entries by now.
                unreachable!()
            }
            EntryTag::Handle => self.handle,
            EntryTag::Smi | EntryTag::JumpTableSmi => Handle::<Object>::from_handle_smi(handle(*self.smi(), isolate)),
            EntryTag::UninitializedJumpTableSmi => unreachable!(),
            EntryTag::RawString => Handle::<Object>::from_handle((*self.raw_string()).string()),
            EntryTag::ConsString => Handle::<Object>::from_handle((*self.cons_string()).allocate_flat_isolate(isolate)),
            EntryTag::HeapNumber => {
                Handle::<Object>::from_handle_number(isolate.factory().new_number_old(*self.heap_number()))
            }
            EntryTag::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                Handle::<Object>::from_handle(
                    bigint_literal_isolate(isolate, self.bigint().c_str()).to_handle_checked(),
                )
            }
            EntryTag::Scope => Handle::<Object>::from_handle((*self.scope()).scope_info()),
            EntryTag::AsyncIteratorSymbol => Handle::<Object>::from_handle(isolate.factory().async_iterator_symbol()),
            EntryTag::ClassFieldsSymbol => Handle::<Object>::from_handle(isolate.factory().class_fields_symbol()),
            EntryTag::EmptyObjectBoilerplateDescription => {
                Handle::<Object>::from_handle(isolate.factory().empty_object_boilerplate_description())
            }
            EntryTag::EmptyArrayBoilerplateDescription => {
                Handle::<Object>::from_handle(isolate.factory().empty_array_boilerplate_description())
            }
            EntryTag::EmptyFixedArray => Handle::<Object>::from_handle(isolate.factory().empty_fixed_array()),
            EntryTag::IteratorSymbol => Handle::<Object>::from_handle(isolate.factory().iterator_symbol()),
            EntryTag::InterpreterTrampolineSymbol => {
                Handle::<Object>::from_handle(isolate.factory().interpreter_trampoline_symbol())
            }
            EntryTag::NaN => Handle::<Object>::from_handle(isolate.factory().nan_value()),
        }
    }

    pub unsafe fn to_handle_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle<Object> {
        match self.tag {
            EntryTag::Deferred => {
                // We shouldn't have any deferred entries by now.
                unreachable!()
            }
            EntryTag::Handle => self.handle,
            EntryTag::Smi | EntryTag::JumpTableSmi => {
                Handle::<Object>::from_handle_smi(handle_local_isolate(*self.smi(), isolate))
            }
            EntryTag::UninitializedJumpTableSmi => unreachable!(),
            EntryTag::RawString => Handle::<Object>::from_handle((*self.raw_string()).string()),
            EntryTag::ConsString => {
                Handle::<Object>::from_handle((*self.cons_string()).allocate_flat_local_isolate(isolate))
            }
            EntryTag::HeapNumber => {
                Handle::<Object>::from_handle_number(isolate.factory().new_number_old(*self.heap_number()))
            }
            EntryTag::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                Handle::<Object>::from_handle(
                    bigint_literal_local_isolate(isolate, self.bigint().c_str()).to_handle_checked(),
                )
            }
            EntryTag::Scope => Handle::<Object>::from_handle((*self.scope()).scope_info()),
            EntryTag::AsyncIteratorSymbol => Handle::<Object>::from_handle(isolate.factory().async_iterator_symbol()),
            EntryTag::ClassFieldsSymbol => Handle::<Object>::from_handle(isolate.factory().class_fields_symbol()),
            EntryTag::EmptyObjectBoilerplateDescription => {
                Handle::<Object>::from_handle(isolate.factory().empty_object_boilerplate_description())
            }
            EntryTag::EmptyArrayBoilerplateDescription => {
                Handle::<Object>::from_handle(isolate.factory().empty_array_boilerplate_description())
            }
            EntryTag::EmptyFixedArray => Handle::<Object>::from_handle(isolate.factory().empty_fixed_array()),
            EntryTag::IteratorSymbol => Handle::<Object>::from_handle(isolate.factory().iterator_symbol()),
            EntryTag::InterpreterTrampolineSymbol => {
                Handle::<Object>::from_handle(isolate.factory().interpreter_trampoline_symbol())
            }
            EntryTag::NaN => Handle::<Object>::from_handle(isolate.factory().nan_value()),
        }
    }
}

rt::forward!(ConstantArrayBuilderEntry as ToHandle<Isolate>: to_handle(&self, isolate: Ptr<Isolate>) -> Handle<Object> = Self::to_handle_isolate);
rt::forward!(ConstantArrayBuilderEntry as ToHandle<LocalIsolate>: to_handle(&self, isolate: Ptr<LocalIsolate>) -> Handle<Object> = Self::to_handle_local_isolate);

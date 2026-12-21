// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data.cc, src/parsing/preparse-data.h

use std::ptr;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::ast::ast::{AstNodeFactory, Declaration};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::logging::{check, check_eq, check_gt, unreachable};
use crate::src::base::vector::Vector;
use crate::src::common::globals::{LanguageMode, MaybeAssignedFlag, NO_SOURCE_POSITION, is_serializable_variable_mode};
use crate::src::copies::lib::memory::{make_unique_on_heap_consumed_preparse_data, make_unique_zone_consumed_preparse_data};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::function_kind::is_default_constructor;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::preparse_data_impl::{
    BaseConsumedPreparseData, BaseConsumedPreparseDataByteData, GetScopeData, ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE,
    OnHeapConsumedPreparseData, ReadingScope, ZONE_CONSUMED_PREPARSE_DATA_VTABLE, ZoneConsumedPreparseData,
    ZonePreparseData, ZoneVectorWrapper,
};
use crate::src::parsing::preparser::PreParser;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_utils::clone_vector;
use rt::{Place as _, Ptr, Text as _};

//
// Skipping inner functions.
//
// Consider the following code:
// (function eager_outer() {
// function lazy_inner() {
// let a;
// function skip_me() { a; }
// }
//
// return lazy_inner;
// })();
//
// ... lazy_inner(); ...
//
// When parsing the code the first time, eager_outer is parsed and lazy_inner
// (and everything inside it) is preparsed. When lazy_inner is called, we don't
// want to parse or preparse skip_me again. Instead, we want to skip over it,
// since it has already been preparsed once.
//
// In order to be able to do this, we need to store the information needed for
// allocating the variables in lazy_inner when we preparse it, and then later do
// scope allocation based on that data.
//
// We need the following data for each scope in lazy_inner's scope tree:
// For each Variable:
// - is_used
// - maybe_assigned
// - has_forced_context_allocation
//
// For each Scope:
// - inner_scope_calls_eval.
//
// ProducedPreparseData implements storing the above mentioned data and
// ConsumedPreparseData implements restoring it (= setting the context
// allocation status of the variables in a Scope (and its subscopes) based on the
// data).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseByteDataConstants {
    pub _empty: u8,
}

impl PreparseByteDataConstants {
    pub const VARINT32_MIN_SIZE: usize = 1;

    pub const VARINT32_MAX_SIZE: usize = 5;

    pub const UINT8_SIZE: usize = 1;

    pub const SKIPPABLE_FUNCTION_MIN_DATA_SIZE: usize = 4 * Self::VARINT32_MIN_SIZE + 1 * Self::UINT8_SIZE;

    /// A skippable function writes up to 5 Varint32s (start_position,
    /// end_position, has_data_and_num_parameters, function_length when
    /// length != num_parameters, and num_inner_functions) plus 1 Quarter
    /// (language_and_super).
    pub const SKIPPABLE_FUNCTION_MAX_DATA_SIZE: usize = 5 * Self::VARINT32_MAX_SIZE + 1 * Self::UINT8_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBuilder {
    pub parent: Ptr<PreparseDataBuilder>,
    pub byte_data: PreparseDataBuilderByteData,
    pub children_buffer: ScopedList<Ptr<PreparseDataBuilder>>,
    /// About the function itself, for the data of the function around it. Its scope
    /// may be gone by the time that data is written.
    pub start_position: i32,
    pub end_position: i32,
    pub num_parameters: i32,
    pub function_length: i32,
    pub num_inner_functions: i32,
    pub num_inner_with_data: i32,
    pub bits: u8,
    pub language_mode: LanguageMode,
}

impl PreparseDataBuilder {
    #[inline(always)]
    pub unsafe fn children(&self) -> Ptr<Vector<Ptr<PreparseDataBuilder>>> {
        Ptr::new(&raw const self.children_buffer as *mut Vector<Ptr<PreparseDataBuilder>>)
    }

    /// Whether we've given up producing the data for this function.
    #[inline(always)]
    pub unsafe fn bailed_out_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_bailed_out(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_data_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_data(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_skippable(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_skippable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn uses_super_property(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_uses_super_property(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }
}

/// For gathering the inner function data and splitting it up according to the
/// laziness boundaries. Each lazy function gets its own
/// ProducedPreparseData, and so do all lazy functions inside it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataGatheringScope {
    pub preparser: Ptr<PreParser>,
    pub builder: Ptr<PreparseDataBuilder>,
}

impl DataGatheringScope {
    #[inline]
    pub unsafe fn new(preparser: Ptr<PreParser>) -> Self { Self { preparser, builder: Ptr::null() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.builder.is_null() {
            return;
        }
        self.close();
    }
}

impl rt::Destroy for DataGatheringScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DataGatheringScope) { DataGatheringScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBuilderByteData {
    /// Once the data is finalized, it lives in a Zone, this implies
    /// is_finalized == true.
    pub zone_byte_data: Vector<u8>,
    pub free_quarters_in_last_byte: u8,
}

impl PreparseDataBuilderByteData {
    /// Only used during construction (is_finalized == false).
    #[inline(always)]
    pub unsafe fn byte_data(&self) -> Ptr<Ptr<vector<u8, allocator<u8>>>> {
        Ptr::new(&raw const self.zone_byte_data as *mut Ptr<vector<u8, allocator<u8>>>)
    }

    #[inline(always)]
    pub unsafe fn index(&self) -> Ptr<i32> { Ptr::new(&raw const self.zone_byte_data as *mut u8).add(8).cast::<i32>() }
}

impl PreparseDataBuilderByteData {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { zone_byte_data: rt::room!(Vector<u8>), free_quarters_in_last_byte: 0 };
        *this.byte_data().m() = Ptr::null();
        *this.index().m() = 0;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseData {
    pub vptr: Ptr<rt::Table>,
}

impl ProducedPreparseData {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PRODUCED_PREPARSE_DATA_VTABLE)) } }

    /// If there is data (if the Scope contains skippable inner functions), move
    /// the data into the heap and return a Handle to it; otherwise return a null
    /// MaybeHandle.
    #[inline(always)]
    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> {
        ((*self.p().cast::<Ptr<ProducedPreparseDataVtable>>()).serialize)(self.p().raw(), isolate.raw())
    }

    /// If there is data (if the Scope contains skippable inner functions), move
    /// the data into the heap and return a Handle to it; otherwise return a null
    /// MaybeHandle.
    #[inline(always)]
    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> {
        ((*self.p().cast::<Ptr<ProducedPreparseDataVtable>>()).serialize_2)(self.p().raw(), isolate.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut ProducedPreparseData, *mut Isolate) -> Handle_2<PreparseData>,
    pub serialize_2: unsafe fn(*mut ProducedPreparseData, *mut LocalIsolate) -> Handle_2<PreparseData>,
    pub serialize_3: unsafe fn(*mut ProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProducedPreparseDataVtable {
            serialize: |p0, p1| rt::pure_virtual(),
            serialize_2: |p0, p1| rt::pure_virtual(),
            serialize_3: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::derives!(ProducedPreparseData as ZoneObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumedPreparseData {
    pub vptr: Ptr<rt::Table>,
}

impl ConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConsumedPreparseDataVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn get_data_for_skippable_function(
        &self,
        zone: Ptr<Zone>,
        start_position: i32,
        end_position: Ptr<i32>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        num_inner_functions: Ptr<i32>,
        uses_super_property: Ptr<bool>,
        language_mode: Ptr<LanguageMode>,
    ) -> Ptr<ProducedPreparseData> {
        Ptr::new(((*self.p().cast::<Ptr<ConsumedPreparseDataVtable>>()).get_data_for_skippable_function)(
            self.p().raw(),
            zone.raw(),
            start_position,
            end_position.raw(),
            num_parameters.raw(),
            function_length.raw(),
            num_inner_functions.raw(),
            uses_super_property.raw(),
            language_mode.raw(),
        ))
    }

    /// Whether the next skippable function starts there.
    #[inline(always)]
    pub unsafe fn has_skippable_function_at(&self, start_position: i32) -> bool {
        ((*self.p().cast::<Ptr<ConsumedPreparseDataVtable>>()).has_skippable_function_at)(
            self.p().raw(),
            start_position,
        )
    }

    /// Restores the information needed for allocating the Scope's (and its
    /// subscopes') variables.
    #[inline(always)]
    pub unsafe fn restore_scope_allocation_data(
        &self,
        scope: Ptr<DeclarationScope>,
        ast_value_factory: Ptr<AstValueFactory>,
        zone: Ptr<Zone>,
    ) {
        ((*self.p().cast::<Ptr<ConsumedPreparseDataVtable>>()).restore_scope_allocation_data)(
            self.p().raw(),
            scope.raw(),
            ast_value_factory.raw(),
            zone.raw(),
        )
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CONSUMED_PREPARSE_DATA_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumedPreparseDataVtable {
    pub destroy: unsafe fn(*mut ConsumedPreparseData),
    pub delete: unsafe fn(*mut ConsumedPreparseData),
    pub get_data_for_skippable_function: unsafe fn(
        *mut ConsumedPreparseData,
        *mut Zone,
        i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut bool,
        *mut LanguageMode,
    ) -> *mut ProducedPreparseData,
    pub has_skippable_function_at: unsafe fn(*mut ConsumedPreparseData, i32) -> bool,
    pub restore_scope_allocation_data:
        unsafe fn(*mut ConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
}

pub static CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConsumedPreparseDataVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| rt::pure_virtual(),
            has_skippable_function_at: |p0, p1| rt::pure_virtual(),
            restore_scope_allocation_data: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl PreparseDataBuilder {
    //
    // Internal data format for the backing store of PreparseDataBuilder and
    // PreparseData::scope_data (on the heap):
    //
    // (Skippable function data:)
    // ------------------------------------
    // | scope_data_start (debug only)    |
    // ------------------------------------
    // | number of inner functions        |
    // ------------------------------------
    // | data for inner function n        |
    // | ...                              |
    // ------------------------------------
    // | data for inner function 1        |
    // | ...                              |
    // ------------------------------------
    // (Scope allocation data:)             << scope_data_start points here in debug
    // ------------------------------------
    // magic value (debug only)
    // ------------------------------------
    // scope positions (debug only)
    // ------------------------------------
    // | scope type << only in debug      |
    // | eval                             |
    // | ----------------------           |
    // | | data for variables |           |
    // | | ...                |           |
    // | ----------------------           |
    // ------------------------------------
    // ------------------------------------
    // | data for inner scope m           | << but not for function scopes
    // | ...                              |
    // ------------------------------------
    // ...
    // ------------------------------------
    // | data for inner scope 1           |
    // | ...                              |
    // ------------------------------------
    //
    // PreparseData::child_data is an array of PreparseData objects, one
    // for each skippable inner function.
    //
    // ConsumedPreparseData wraps a PreparseData and reads data from it.

    /// Create a PreparseDataBuilder object which will collect data as we
    /// parse.
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        parent_builder: Ptr<Self>,
        children_buffer: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>,
    ) {
        self.m().parent = parent_builder;
        self.m().byte_data = PreparseDataBuilderByteData::new();
        self.m().children_buffer = <ScopedList<Ptr<Self>>>::new(children_buffer);
        self.m().start_position = NO_SOURCE_POSITION;
        self.m().end_position = NO_SOURCE_POSITION;
        self.m().num_parameters = -1;
        self.m().function_length = -1;
        self.m().num_inner_functions = 0;
        self.m().num_inner_with_data = 0;
        self.m().bits = 0;
        self.m().language_mode = LanguageMode::Sloppy;
    }
}

impl DataGatheringScope {
    pub unsafe fn start(&self, function_scope: Ptr<DeclarationScope>) {
        let main_zone = self.preparser.main_zone();
        self.m().builder = main_zone.make_preparse_data_builder(
            main_zone,
            self.preparser.preparse_data_builder(),
            self.preparser.preparse_data_builder_buffer(),
        );
        self.preparser.set_preparse_data_builder(self.builder);
        function_scope.set_preparse_data_builder(self.builder);
    }

    pub unsafe fn close(&self) {
        let parent = self.builder.parent;
        self.preparser.set_preparse_data_builder(parent);
        self.builder.finalize_children(self.preparser.main_zone());
        if parent.is_null() {
            return;
        }
        if !self.builder.has_data_for_parent() {
            return;
        }
        parent.add_child(self.builder);
    }
}

impl PreparseDataBuilderByteData {
    pub unsafe fn start(&self, buffer: Ptr<vector<u8, allocator<u8>>>) {
        // DCHECK(!is_finalized);
        *self.byte_data().m() = buffer;
        // DCHECK_EQ(byte_data->size(), 0);
        rt::dcheck!(*self.index() == 0);
    }

    pub unsafe fn finalize(&self, zone: Ptr<Zone>) {
        let raw_zone_data = zone.allocate_array::<u8>(*self.index() as usize);
        rt::memcpy(
            raw_zone_data.cast::<rt::c_void>(),
            (*self.byte_data()).data_mut().cast::<rt::c_void>(),
            *self.index() as usize,
        );
        (*self.byte_data()).resize(0);
        self.m().zone_byte_data = Vector::with_data(raw_zone_data, *self.index() as usize);
    }

    pub unsafe fn reserve(&self, bytes: usize) {
        // Make sure we have at least {bytes} capacity left in the buffer.
        // DCHECK_LE(length(), byte_data->size());
        let capacity = (*self.byte_data()).size().wrapping_sub(self.length() as usize);
        if capacity >= bytes {
            return;
        }
        let delta = bytes.wrapping_sub(capacity);
        (*self.byte_data()).insert_str_usize(
            __wrap_iter::from_ptr((*self.byte_data()).end_mut()),
            delta,
            Ptr::to(&mut 0),
        );
    }

    pub unsafe fn length(&self) -> i32 { *self.index() }

    pub unsafe fn add(&self, byte: u8) {
        rt::dcheck!(0 <= *self.index());
        // DCHECK_LT(index, byte_data->size());
        *(*self.byte_data())
            .index_mut({
                let p = self.index();
                let v = *p;
                *p.m() = v.wrapping_add(1);
                v
            } as usize)
            .m() = byte;
    }

    pub unsafe fn write_varint32(&self, mut data: u32) {
        // See ValueSerializer::write_varint.
        loop {
            let mut next_byte = (data & 0x7F) as u8;
            data >>= 7;
            // Add continue bit.
            if data != 0 {
                next_byte |= 0x80;
            }
            self.add(next_byte & 0xFF);
            if data == 0 {
                break;
            }
        }
        self.m().free_quarters_in_last_byte = 0;
    }

    pub unsafe fn write_uint8(&self, data: u8) {
        // DCHECK(!is_finalized);
        self.add(data);
        self.m().free_quarters_in_last_byte = 0;
    }

    pub unsafe fn write_quarter(&self, data: u8) {
        // DCHECK(!is_finalized);
        rt::dcheck!(data <= 3);
        if self.free_quarters_in_last_byte == 0 {
            self.add(0);
            self.m().free_quarters_in_last_byte = 3;
        } else {
            self.m().free_quarters_in_last_byte = self.free_quarters_in_last_byte.wrapping_sub(1);
        }
        let shift_amount = self.free_quarters_in_last_byte.wrapping_mul(2);
        // DCHECK_EQ(byte_data->at(index - 1) & (3 << shift_amount), 0);
        *(*self.byte_data()).index_mut((*self.index()).wrapping_sub(1) as usize).m() |=
            (data as i32).wrapping_shl(shift_amount as u32) as u8;
    }
}

impl DataGatheringScope {
    pub unsafe fn set_skippable_function(
        &self,
        function_scope: Ptr<DeclarationScope>,
        function_length: i32,
        num_inner_functions: i32,
    ) {
        self.builder.set_skippable_function(function_scope, function_length, num_inner_functions);
        self.builder.parent.set_has_data(true);
    }
}

impl PreparseDataBuilder {
    /// Saves what the function around it has to know about this function.
    pub unsafe fn set_skippable_function(
        &self,
        function_scope: Ptr<DeclarationScope>,
        function_length: i32,
        num_inner_functions: i32,
    ) {
        rt::dcheck!(!self.is_skippable());
        self.set_is_skippable(true);
        self.m().start_position = function_scope.start_position();
        self.m().end_position = function_scope.end_position();
        self.m().num_parameters = function_scope.num_parameters();
        self.m().language_mode = function_scope.language_mode();
        self.set_uses_super_property(function_scope.uses_super_property());
        rt::dcheck!(self.num_inner_functions == 0);
        self.m().function_length = function_length;
        self.m().num_inner_functions = num_inner_functions;
    }

    /// The same as a DataGatheringScope for a function that is done already.
    pub unsafe fn add_skippable_function(&self, function: Ptr<Self>) {
        rt::dcheck!(function.is_skippable());
        rt::dcheck!(function.parent.is_null());
        function.m().parent = self.p();
        self.set_has_data(true);
        self.add_child(function);
    }

    pub unsafe fn has_inner_functions(&self) -> bool { !self.children().empty() }

    pub unsafe fn has_data(&self) -> bool { !self.bailed_out_bit() && self.has_data_bit() }

    pub unsafe fn has_data_for_parent(&self) -> bool { self.has_data() || self.is_skippable() }

    pub unsafe fn add_child(&self, child: Ptr<Self>) {
        // DCHECK(!finalized_children);
        self.children_buffer.add(child);
    }

    pub unsafe fn finalize_children(&self, zone: Ptr<Zone>) {
        // DCHECK(!finalized_children);
        let children = clone_vector(zone, self.children_buffer.to_const_vector());
        self.children_buffer.rewind(0);
        *self.children().m() = children;
    }

    pub unsafe fn scope_needs_data(scope: Ptr<Scope>) -> bool {
        if scope.is_function_scope() {
            // Default constructors don't need data (they cannot contain inner functions
            // defined by the user). Other functions do.
            return !is_default_constructor(scope.as_declaration_scope_mut().function_kind());
        }
        // A function that would need data was in here.
        if scope.has_removed_inner_function() {
            return true;
        }
        if !scope.is_hidden() {
            let range = scope.locals();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let var = *begin.deref();
                if is_serializable_variable_mode(var.mode()) {
                    return true;
                }
                begin.inc();
            }
        }
        let mut inner = scope.inner_scope();
        while !inner.is_null() {
            if Self::scope_needs_data(inner) {
                return true;
            }
            inner = inner.sibling();
        }
        false
    }

    pub unsafe fn save_data_for_skippable_function(&self, builder: Ptr<Self>) -> bool {
        rt::dcheck!(builder.is_skippable());
        // Start position is used for a sanity check when consuming the data, we could
        // remove it in the future if we're very pressed for space but it's been good
        // at catching bugs in the wild so far.
        self.byte_data.write_varint32(builder.start_position as u32);
        self.byte_data.write_varint32(builder.end_position as u32);
        let has_data = builder.has_data();
        let length_equals_parameters = builder.num_parameters == builder.function_length;
        let has_data_and_num_parameters = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(has_data)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(length_equals_parameters)
            | <BitField<u16, 2, 16>>::encode::<{ BIT_FIELD_SHIFT_2 }>(builder.num_parameters as u16);
        self.byte_data.write_varint32(has_data_and_num_parameters);
        if !length_equals_parameters {
            self.byte_data.write_varint32(builder.function_length as u32);
        }
        self.byte_data.write_varint32(builder.num_inner_functions as u32);
        let language_and_super = BitField::<LanguageMode, 0, 1, u8>::encode(builder.language_mode)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(builder.uses_super_property());
        self.byte_data.write_quarter(language_and_super);
        has_data
    }

    /// Saves the information needed for allocating the Scope's (and its
    /// subscopes') variables.
    pub unsafe fn save_scope_allocation_data(
        &self,
        scope: Ptr<DeclarationScope>,
        buffer: Ptr<vector<u8, allocator<u8>>>,
        zone: Ptr<Zone>,
    ) {
        if !self.has_data_bit() {
            return;
        }
        rt::dcheck!(self.has_inner_functions());
        self.byte_data.start(buffer);
        self.byte_data.reserve(PreparseByteDataConstants::VARINT32_MAX_SIZE.wrapping_add(
            self.children().size().wrapping_mul(PreparseByteDataConstants::SKIPPABLE_FUNCTION_MAX_DATA_SIZE),
        ));
        // DCHECK(finalized_children);
        self.byte_data.write_varint32(self.children().size() as u32);
        for builder in rt::each(self.children().begin(), self.children().end()) {
            // Keep track of functions with inner data. {children} contains also the
            // builders that have no inner functions at all.
            if self.save_data_for_skippable_function(*builder) {
                self.m().num_inner_with_data = self.num_inner_with_data.wrapping_add(1);
            }
        }
        // Don't save incomplete scope information when bailed out.
        if !self.bailed_out_bit() {
            if Self::scope_needs_data(scope.cast()) {
                self.save_data_for_scope(scope.cast());
            }
        }
        self.byte_data.finalize(zone);
    }

    pub unsafe fn save_data_for_scope(&self, scope: Ptr<Scope>) {
        rt::dcheck!(scope.end_position() != NO_SOURCE_POSITION);
        rt::dcheck!(Self::scope_needs_data(scope));
        let scope_data_flags = BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(
            scope.is_declaration_scope() && scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars(),
        ) | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            scope.inner_scope_calls_eval(),
        ) | BitField::<bool, 2, 1, u8>::encode::<{ BIT_FIELD_SHIFT_2 }>(
            scope.is_function_scope() && scope.as_declaration_scope_mut().needs_private_name_context_chain_recalc(),
        ) | BitField::<bool, 3, 1, u8>::encode::<{ BIT_FIELD_SHIFT_3 }>(
            scope.is_class_scope() && scope.as_class_scope_mut().should_save_class_variable(),
        );
        self.byte_data.reserve(PreparseByteDataConstants::UINT8_SIZE);
        self.byte_data.write_uint8(scope_data_flags);
        if scope.is_function_scope() {
            let function = scope.as_declaration_scope_mut().function_var();
            if !function.is_null() {
                self.save_data_for_variable(function);
            }
        }
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let var = *begin.deref();
            if is_serializable_variable_mode(var.mode()) {
                self.save_data_for_variable(var);
            }
            begin.inc();
        }
        self.save_data_for_inner_scopes(scope);
    }

    pub unsafe fn save_data_for_variable(&self, var: Ptr<Variable>) {
        let variable_data =
            BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(matches!(
                var.maybe_assigned(),
                MaybeAssignedFlag::MaybeAssigned
            )) | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(var.has_forced_context_allocation());
        self.byte_data.reserve(PreparseByteDataConstants::UINT8_SIZE);
        self.byte_data.write_quarter(variable_data);
    }

    pub unsafe fn save_data_for_inner_scopes(&self, scope: Ptr<Scope>) {
        // Inner scopes are stored in the reverse order, but we'd like to write the
        // data in the logical order. There might be many inner scopes, so we don't
        // want to recurse here.
        let mut inner = scope.inner_scope();
        while !inner.is_null() {
            'next: {
                if inner.is_skippable_function_scope() {
                    // Don't save data about function scopes, since they'll have their own
                    // PreparseDataBuilder where their data is saved.
                    rt::dcheck!(!inner.as_declaration_scope_mut().preparse_data_builder().is_null());
                    break 'next;
                }
                if !Self::scope_needs_data(inner) {
                    break 'next;
                }
                self.save_data_for_scope(inner);
            }
            inner = inner.sibling();
        }
    }
}

impl PreparseDataBuilderByteData {
    pub unsafe fn copy_to_heap(&self, isolate: Ptr<Isolate>, children_length: i32) -> Handle_2<PreparseData> {
        // DCHECK(is_finalized);
        let data_length = self.zone_byte_data.length();
        let data = isolate.factory().new_preparse_data::<Isolate>(data_length, children_length);
        data.copy_in(0, self.zone_byte_data.begin(), data_length);
        data
    }

    pub unsafe fn copy_to_local_heap(
        &self,
        isolate: Ptr<LocalIsolate>,
        children_length: i32,
    ) -> Handle_2<PreparseData> {
        // DCHECK(is_finalized);
        let data_length = self.zone_byte_data.length();
        let data = isolate.factory().new_preparse_data::<LocalIsolate>(data_length, children_length);
        data.copy_in(0, self.zone_byte_data.begin(), data_length);
        data
    }
}

impl PreparseDataBuilder {
    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> {
        rt::dcheck!(self.has_data());
        // DCHECK(!ThisOrParentBailedOut());
        let data = self.byte_data.copy_to_heap(isolate, self.num_inner_with_data);
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each(self.children().begin(), self.children().end()) {
            if !(*builder).has_data() {
                continue;
            }
            let child_data = <DirectHandle<PreparseData>>::from_handle((*builder).serialize(isolate));
            data.set_child(i, child_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            i = i.wrapping_add(1);
        }
        // DCHECK_EQ(i, data->children_length());
        data
    }

    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> {
        rt::dcheck!(self.has_data());
        // DCHECK(!ThisOrParentBailedOut());
        let data = self.byte_data.copy_to_local_heap(isolate, self.num_inner_with_data);
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each(self.children().begin(), self.children().end()) {
            if !(*builder).has_data() {
                continue;
            }
            let child_data = <DirectHandle<PreparseData>>::from_handle((*builder).serialize_local_isolate(isolate));
            data.set_child(i, child_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            i = i.wrapping_add(1);
        }
        // DCHECK_EQ(i, data->children_length());
        data
    }

    pub unsafe fn serialize_zone(&self, zone: Ptr<Zone>) -> Ptr<ZonePreparseData> {
        rt::dcheck!(self.has_data());
        // DCHECK(!ThisOrParentBailedOut());
        let data = self.byte_data.copy_to_zone(zone, self.num_inner_with_data);
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each(self.children().begin(), self.children().end()) {
            if !(*builder).has_data() {
                continue;
            }
            let child = (*builder).serialize_zone(zone);
            data.set_child(i, child);
            i = i.wrapping_add(1);
        }
        rt::dcheck!(i == data.children_length());
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseData {
    pub base: ProducedPreparseData,
    pub builder: Ptr<PreparseDataBuilder>,
}

rt::derives!(BuilderProducedPreparseData, base: ProducedPreparseData);

impl BuilderProducedPreparseData {
    #[inline]
    pub unsafe fn new(builder: Ptr<PreparseDataBuilder>) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), builder };
        this.vptr = Ptr::new(rt::table!(BUILDER_PRODUCED_PREPARSE_DATA_VTABLE));
        rt::dcheck!(builder.has_data());
        this
    }

    #[inline]
    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> { self.builder.serialize(isolate) }

    #[inline]
    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> {
        self.builder.serialize_local_isolate(isolate)
    }

    #[inline]
    pub unsafe fn serialize_zone(&self, zone: Ptr<Zone>) -> Ptr<ZonePreparseData> { self.builder.serialize_zone(zone) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut BuilderProducedPreparseData, *mut Isolate) -> Handle_2<PreparseData>,
    pub serialize_2: unsafe fn(*mut BuilderProducedPreparseData, *mut LocalIsolate) -> Handle_2<PreparseData>,
    pub serialize_3: unsafe fn(*mut BuilderProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static BUILDER_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<BuilderProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BuilderProducedPreparseDataVtable {
            serialize: |p0, p1| unsafe { (*p0).serialize(Ptr::new(p1)) },
            serialize_2: |p0, p1| unsafe { (*p0).serialize_local_isolate(Ptr::new(p1)) },
            serialize_3: |p0, p1| unsafe {
                let p_ = (*p0).serialize_zone(Ptr::new(p1));
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data: Handle_2<PreparseData>,
}

rt::derives!(OnHeapProducedPreparseData, base: ProducedPreparseData);

impl OnHeapProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: Handle_2<PreparseData>) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data };
        this.vptr = Ptr::new(rt::table!(ON_HEAP_PRODUCED_PREPARSE_DATA_VTABLE));
        this
    }

    #[inline]
    // DCHECK(!data.is_null());
    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> { self.data }

    #[inline]
    // DCHECK(!data.is_null());
    // DCHECK_IMPLIES(!isolate->is_main_thread(), isolate->heap()->ContainsLocalHandle(data.location()));
    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> { self.data }

    #[inline]
    pub unsafe fn serialize_zone(&self, zone: Ptr<Zone>) -> Ptr<ZonePreparseData> {
        // Not required.
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut OnHeapProducedPreparseData, *mut Isolate) -> Handle_2<PreparseData>,
    pub serialize_2: unsafe fn(*mut OnHeapProducedPreparseData, *mut LocalIsolate) -> Handle_2<PreparseData>,
    pub serialize_3: unsafe fn(*mut OnHeapProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static ON_HEAP_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<OnHeapProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OnHeapProducedPreparseDataVtable {
            serialize: |p0, p1| unsafe { (*p0).serialize(Ptr::new(p1)) },
            serialize_2: |p0, p1| unsafe { (*p0).serialize_local_isolate(Ptr::new(p1)) },
            serialize_3: |p0, p1| unsafe {
                let p_ = (*p0).serialize_zone(Ptr::new(p1));
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data: Ptr<ZonePreparseData>,
}

rt::derives!(ZoneProducedPreparseData, base: ProducedPreparseData);

impl ZoneProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: Ptr<ZonePreparseData>) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data };
        this.vptr = Ptr::new(rt::table!(ZONE_PRODUCED_PREPARSE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> { self.data.serialize(isolate) }

    #[inline]
    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> {
        self.data.serialize_local_isolate(isolate)
    }

    #[inline]
    pub unsafe fn serialize_zone(&self, zone: Ptr<Zone>) -> Ptr<ZonePreparseData> {
        let mut data = Vector::with_data(self.data.byte_data().data_mut(), self.data.byte_data().size());
        zone.make_zone_preparse_data(zone, data.p(), self.data.children_length())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut ZoneProducedPreparseData, *mut Isolate) -> Handle_2<PreparseData>,
    pub serialize_2: unsafe fn(*mut ZoneProducedPreparseData, *mut LocalIsolate) -> Handle_2<PreparseData>,
    pub serialize_3: unsafe fn(*mut ZoneProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static ZONE_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ZoneProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneProducedPreparseDataVtable {
            serialize: |p0, p1| unsafe { (*p0).serialize(Ptr::new(p1)) },
            serialize_2: |p0, p1| unsafe { (*p0).serialize_local_isolate(Ptr::new(p1)) },
            serialize_3: |p0, p1| unsafe {
                let p_ = (*p0).serialize_zone(Ptr::new(p1));
                p_.raw()
            },
        },
    },));

impl ProducedPreparseData {
    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData in zone.
    pub unsafe fn for_(builder: Ptr<PreparseDataBuilder>, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make(BuilderProducedPreparseData::new(builder)).cast()
    }

    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData on the heap.
    pub unsafe fn for_preparse_data(data: Handle_2<PreparseData>, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make(OnHeapProducedPreparseData::new(data)).cast()
    }

    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData in zone.
    pub unsafe fn for_zone_preparse_data(data: Ptr<ZonePreparseData>, zone: Ptr<Zone>) -> Ptr<Self> {
        zone.make(ZoneProducedPreparseData::new(data)).cast()
    }
}

pub trait HasRemainingBytes: Sized {
    unsafe fn has_remaining_bytes(&self, bytes: usize) -> bool;
}

pub trait ReadVarint32: Sized {
    unsafe fn read_varint32(&self) -> i32;
}

impl<Data: Copy> BaseConsumedPreparseData<Data> {
    pub unsafe fn read_number_of_skippable_functions(&self)
    where
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadVarint32,
    {
        if self.remaining_skippable_functions >= 0 {
            return;
        }
        check!(
            <BaseConsumedPreparseDataByteData<Data> as HasRemainingBytes>::has_remaining_bytes(
                &self.scope_data,
                PreparseByteDataConstants::VARINT32_MIN_SIZE
            ),
            c"scope_data_->HasRemainingBytes(ByteData::kVarint32MinSize)"
        );
        self.m().remaining_skippable_functions =
            <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
    }

    pub unsafe fn has_skippable_function_at<T: Copy>(&self, start_position: i32) -> bool
    where
        T: GetScopeData<Data>,
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadVarint32,
    {
        ReadingScope::<Data>::new::<T>(self.p());
        self.read_number_of_skippable_functions();
        if self.remaining_skippable_functions == 0 {
            return false;
        }
        check!(
            <BaseConsumedPreparseDataByteData<Data> as HasRemainingBytes>::has_remaining_bytes(
                &self.scope_data,
                PreparseByteDataConstants::SKIPPABLE_FUNCTION_MIN_DATA_SIZE
            ),
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let position = self.scope_data.position();
        let start_position_from_data =
            <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
        self.scope_data.set_position(position);
        start_position == start_position_from_data
    }

    pub unsafe fn get_data_for_skippable_function<T: Copy>(
        &self,
        zone: Ptr<Zone>,
        start_position: i32,
        end_position: Ptr<i32>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        num_inner_functions: Ptr<i32>,
        uses_super_property: Ptr<bool>,
        language_mode: Ptr<LanguageMode>,
    ) -> Ptr<ProducedPreparseData>
    where
        T: GetScopeData<Data> + GetChildData,
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadVarint32 + ReadQuarter,
    {
        // The skippable function *must* be the next function in the data. Use the
        // start position as a sanity check.
        ReadingScope::<Data>::new::<T>(self.p());
        self.read_number_of_skippable_functions();
        check_gt!(self.remaining_skippable_functions, 0, c"remaining_skippable_functions_ > 0");
        self.m().remaining_skippable_functions = self.remaining_skippable_functions.wrapping_sub(1);
        check!(
            <BaseConsumedPreparseDataByteData<Data> as HasRemainingBytes>::has_remaining_bytes(
                &self.scope_data,
                PreparseByteDataConstants::SKIPPABLE_FUNCTION_MIN_DATA_SIZE
            ),
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let start_position_from_data =
            <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
        check_eq!(start_position, start_position_from_data, c"start_position == start_position_from_data");
        *end_position.m() = <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
        check_gt!(*end_position, start_position, c"*end_position > start_position");
        let has_data_and_num_parameters =
            <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data) as u32;
        let has_data =
            <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        *num_parameters.m() = <BitField<u16, 2, 16>>::decode::<
            { <BitField<u16, 2, 16>>::MASK_U16 },
            { BIT_FIELD_SHIFT_2 },
        >(has_data_and_num_parameters) as i32;
        let length_equals_parameters =
            <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        if length_equals_parameters {
            *function_length.m() = *num_parameters;
        } else {
            *function_length.m() =
                <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
        }
        *num_inner_functions.m() =
            <BaseConsumedPreparseDataByteData<Data> as ReadVarint32>::read_varint32(&self.scope_data);
        let language_and_super =
            <BaseConsumedPreparseDataByteData<Data> as ReadQuarter>::read_quarter(&self.scope_data);
        *language_mode.m() = BitField::<LanguageMode, 0, 1, u8>::decode(language_and_super);
        *uses_super_property.m() =
            BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(language_and_super);
        if !has_data {
            return Ptr::null();
        }
        // Retrieve the corresponding PreparseData and associate it to the
        // skipped function. If the skipped functions contains inner functions, those
        // can be skipped when the skipped function is eagerly parsed.
        let v = self.child_index;
        self.m().child_index = v.wrapping_add(1);
        self.p().cast::<T>().get_child_data(zone, v)
    }

    pub unsafe fn restore_scope_allocation_data<T: Copy>(
        &self,
        scope: Ptr<DeclarationScope>,
        ast_value_factory: Ptr<AstValueFactory>,
        zone: Ptr<Zone>,
    ) where
        T: GetScopeData<Data>,
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadUint8 + ReadQuarter,
    {
        // DCHECK_EQ(scope->scope_type(), ScopeType::FUNCTION_SCOPE);
        ReadingScope::<Data>::new::<T>(self.p());
        self.restore_data_for_scope(scope.cast(), ast_value_factory, zone);
        // Check that we consumed all scope data.
        // DCHECK_EQ(scope_data->remaining_bytes(), 0);
    }

    pub unsafe fn restore_data_for_scope(
        &self,
        scope: Ptr<Scope>,
        ast_value_factory: Ptr<AstValueFactory>,
        zone: Ptr<Zone>,
    ) where
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadUint8 + ReadQuarter,
    {
        if scope.is_declaration_scope() && scope.as_declaration_scope_mut().is_skipped_function() {
            return;
        }
        // It's possible that scope is not present in the data at all (since PreParser
        // doesn't create the corresponding scope). In this case, the Scope won't
        // contain any variables for which we need the data.
        if !PreparseDataBuilder::scope_needs_data(scope) {
            return;
        }
        // scope_type is stored only in debug mode.
        // DCHECK_EQ(scope_data->ReadUint8(), scope->scope_type());
        check!(
            <BaseConsumedPreparseDataByteData<Data> as HasRemainingBytes>::has_remaining_bytes(
                &self.scope_data,
                PreparseByteDataConstants::UINT8_SIZE
            ),
            c"scope_data_->HasRemainingBytes(ByteData::kUint8Size)"
        );
        let scope_data_flags =
            <BaseConsumedPreparseDataByteData<Data> as ReadUint8>::read_uint8(&self.scope_data) as u32;
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            scope.record_eval_call();
        }
        if BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            scope.record_inner_scope_eval_call();
        }
        if BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            scope.as_declaration_scope_mut().record_needs_private_name_context_chain_recalc();
        }
        if BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            let mut var = scope.as_class_scope_mut().class_variable();
            // An anonymous class whose class variable needs to be saved might not
            // have the class variable created during reparse since we skip parsing
            // the inner scopes that contain potential access to static private
            // methods. So create it now.
            if var.is_null() {
                // DCHECK(scope->as_class_scope()->is_anonymous_class());
                var = scope.as_class_scope_mut().declare_class_variable(
                    ast_value_factory,
                    ast_value_factory.empty_string(),
                    NO_SOURCE_POSITION,
                );
                let factory = AstNodeFactory::new(ast_value_factory, zone);
                let declaration = factory.new_variable_declaration(NO_SOURCE_POSITION).cast::<Declaration>();
                (*scope.declarations()).add(declaration);
                declaration.set_var(var);
            }
            var.set_is_used();
            var.force_context_allocation();
            var.set_maybe_assigned();
            scope.as_class_scope_mut().set_should_save_class_variable();
        }
        if scope.is_function_scope() {
            let function = scope.as_declaration_scope_mut().function_var();
            if !function.is_null() {
                self.restore_data_for_variable(function);
            }
        }
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let mut var = *begin.deref();
            if is_serializable_variable_mode(var.mode()) {
                self.restore_data_for_variable(var);
            }
            begin.inc();
        }
        self.restore_data_for_inner_scopes(scope, ast_value_factory, zone);
    }

    pub unsafe fn restore_data_for_variable(&self, var: Ptr<Variable>)
    where
        BaseConsumedPreparseDataByteData<Data>: ReadQuarter,
    {
        let variable_data = <BaseConsumedPreparseDataByteData<Data> as ReadQuarter>::read_quarter(&self.scope_data);
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(variable_data) {
            var.set_maybe_assigned_2();
        }
        if BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(variable_data) {
            var.set_is_used();
            var.force_context_allocation();
        }
    }

    pub unsafe fn restore_data_for_inner_scopes(
        &self,
        scope: Ptr<Scope>,
        ast_value_factory: Ptr<AstValueFactory>,
        zone: Ptr<Zone>,
    ) where
        BaseConsumedPreparseDataByteData<Data>: HasRemainingBytes + ReadUint8 + ReadQuarter,
    {
        let mut inner = scope.inner_scope();
        while !inner.is_null() {
            self.restore_data_for_scope(inner, ast_value_factory, zone);
            inner = inner.sibling();
        }
    }
}

pub trait ReadQuarter: Sized {
    unsafe fn read_quarter(&self) -> u8;
}

pub trait GetChildData: Sized {
    unsafe fn get_child_data(&self, zone: Ptr<Zone>, child_index: i32) -> Ptr<ProducedPreparseData>;
}

pub trait ReadUint8: Sized {
    unsafe fn read_uint8(&self) -> u8;
}

impl OnHeapConsumedPreparseData {
    pub unsafe fn get_scope_data(&self) -> Tagged<PreparseData> { self.data.deref() }
}

rt::forward!(OnHeapConsumedPreparseData as GetScopeData<Tagged<PreparseData>>: get_scope_data(&self) -> Tagged<PreparseData> = Self::get_scope_data);

impl OnHeapConsumedPreparseData {
    pub unsafe fn get_child_data(&self, zone: Ptr<Zone>, index: i32) -> Ptr<ProducedPreparseData> {
        let child_data_handle = Handle_2::with_object_local_isolate(self.data.get_child(index), self.isolate);
        ProducedPreparseData::for_preparse_data(child_data_handle, zone)
    }
}

rt::forward!(OnHeapConsumedPreparseData as GetChildData: get_child_data(&self, zone: Ptr<Zone>, index: i32) -> Ptr<ProducedPreparseData> = Self::get_child_data);

impl OnHeapConsumedPreparseData {
    pub unsafe fn construct(&self, isolate: Ptr<LocalIsolate>, data: Handle_2<PreparseData>) {
        *self.p().cast::<BaseConsumedPreparseData<Tagged<PreparseData>>>().m() =
            BaseConsumedPreparseData::<Tagged<PreparseData>>::new();
        self.m().vptr = Ptr::new(rt::table!(ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE));
        self.m().isolate = isolate;
        self.m().data = data;
        rt::dcheck!(!isolate.is_null());
        // DCHECK(is_preparse_data(*data));
        // DCHECK(VerifyDataStart());
    }
}

impl ZonePreparseData {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, byte_data: Ptr<Vector<u8>>, children_length: i32) {
        self.m().byte_data = ZoneVector::with_first(byte_data.begin(), byte_data.end(), zone);
        self.m().children = ZoneVector::<Ptr<Self>>::with_size_usize_zone(children_length as usize, zone);
    }

    pub unsafe fn serialize(&self, isolate: Ptr<Isolate>) -> Handle_2<PreparseData> {
        let data_size = self.byte_data().size() as i32;
        let child_data_length = self.children_length();
        let result = isolate.factory().new_preparse_data::<Isolate>(data_size, child_data_length);
        result.copy_in(0, self.byte_data().data_mut(), data_size);
        for i in 0..child_data_length {
            let child = self.get_child(i);
            rt::dcheck!(!child.is_null());
            let child_data = <DirectHandle<PreparseData>>::from_handle(child.serialize(isolate));
            result.set_child(i, child_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        result
    }

    pub unsafe fn serialize_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<PreparseData> {
        let data_size = self.byte_data().size() as i32;
        let child_data_length = self.children_length();
        let result = isolate.factory().new_preparse_data::<LocalIsolate>(data_size, child_data_length);
        result.copy_in(0, self.byte_data().data_mut(), data_size);
        for i in 0..child_data_length {
            let child = self.get_child(i);
            rt::dcheck!(!child.is_null());
            let child_data = <DirectHandle<PreparseData>>::from_handle(child.serialize_local_isolate(isolate));
            result.set_child(i, child_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        result
    }
}

impl ZoneConsumedPreparseData {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, data: Ptr<ZonePreparseData>) {
        *self.p().cast::<BaseConsumedPreparseData<ZoneVectorWrapper>>().m() =
            BaseConsumedPreparseData::<ZoneVectorWrapper>::new();
        self.m().vptr = Ptr::new(rt::table!(ZONE_CONSUMED_PREPARSE_DATA_VTABLE));
        self.m().data = data;
        self.m().scope_data_wrapper = ZoneVectorWrapper::with_data(self.data.byte_data());
        // DCHECK(VerifyDataStart());
    }

    pub unsafe fn get_scope_data(&self) -> ZoneVectorWrapper { self.scope_data_wrapper }
}

rt::forward!(ZoneConsumedPreparseData as GetScopeData<ZoneVectorWrapper>: get_scope_data(&self) -> ZoneVectorWrapper = Self::get_scope_data);

impl ZoneConsumedPreparseData {
    pub unsafe fn get_child_data(&self, zone: Ptr<Zone>, child_index: i32) -> Ptr<ProducedPreparseData> {
        check_gt!(self.data.children_length(), child_index, c"data_->children_length() > child_index");
        let child_data = self.data.get_child(child_index);
        if child_data.is_null() {
            return Ptr::null();
        }
        ProducedPreparseData::for_zone_preparse_data(child_data, zone)
    }
}

rt::forward!(ZoneConsumedPreparseData as GetChildData: get_child_data(&self, zone: Ptr<Zone>, child_index: i32) -> Ptr<ProducedPreparseData> = Self::get_child_data);

impl ConsumedPreparseData {
    pub unsafe fn for_(isolate: Ptr<Isolate>, data: Handle_2<PreparseData>) -> unique_ptr<Self, default_delete<Self>> {
        Self::for_local_isolate(isolate.main_thread_local_isolate(), data)
    }

    // DCHECK(!data.is_null());
    pub unsafe fn for_local_isolate(
        isolate: Ptr<LocalIsolate>,
        data: Handle_2<PreparseData>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_on_heap_consumed_preparse_data(Ptr::to(
            &mut rt::scoped(make_unique_on_heap_consumed_preparse_data(isolate, data)).0,
        ))
    }

    /// Creates a ConsumedPreparseData representing the data of an off-heap
    /// ZonePreparseData |data|.
    pub unsafe fn for_zone(zone: Ptr<Zone>, data: Ptr<ZonePreparseData>) -> unique_ptr<Self, default_delete<Self>> {
        if data.is_null() {
            return unique_ptr::new();
        }
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_zone_consumed_preparse_data(Ptr::to(
            &mut rt::scoped(make_unique_zone_consumed_preparse_data(zone, data)).0,
        ))
    }
}

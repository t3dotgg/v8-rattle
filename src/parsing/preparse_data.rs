// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data.cc, src/parsing/preparse-data.h

use std::ptr;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::ast::ast::{AstNodeFactory, Declaration};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{ClassScope, DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::logging::{check, check_eq, check_gt, unreachable};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::Vector;
use crate::src::codegen::compiler::Serialize;
use crate::src::common::globals::{LanguageMode, MaybeAssignedFlag, NO_SOURCE_POSITION, is_serializable_variable_mode};
use crate::src::copies::lib::memory::{make_unique_on_heap_consumed_preparse_data, make_unique_zone_consumed_preparse_data};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::function_kind::is_default_constructor;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::{ParserBase, ParserBaseParser};
use crate::src::parsing::preparse_data_impl::{
    BaseConsumedPreparseData, BaseConsumedPreparseDataByteData, GetScopeData, ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE,
    OnHeapConsumedPreparseData, ReadingScope, ZONE_CONSUMED_PREPARSE_DATA_VTABLE, ZoneConsumedPreparseData,
    ZonePreparseData, ZoneVectorWrapper,
};
use crate::src::parsing::preparser::{ParserTypesPreParser, PreParser, PreParserFactory, PreParserFuncNameInferrer};
use crate::src::utils::scoped_list::ScopedList;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_utils::clone_vector;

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
    pub parent: *mut PreparseDataBuilder,
    pub byte_data: PreparseDataBuilderByteData,
    pub children_buffer: ScopedList<*mut PreparseDataBuilder>,
    pub function_scope: *mut DeclarationScope,
    pub function_length: i32,
    pub num_inner_functions: i32,
    pub num_inner_with_data: i32,
    pub bits: u8,
}

impl PreparseDataBuilder {
    #[inline(always)]
    pub unsafe fn children(&self) -> *mut Vector<*mut PreparseDataBuilder> {
        &raw const self.children_buffer as *mut Vector<*mut PreparseDataBuilder>
    }

    /// Whether we've given up producing the data for this function.
    #[inline(always)]
    pub unsafe fn bailed_out_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_bailed_out(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_data_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_data(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

/// For gathering the inner function data and splitting it up according to the
/// laziness boundaries. Each lazy function gets its own
/// ProducedPreparseData, and so do all lazy functions inside it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataGatheringScope {
    pub preparser: *mut PreParser,
    pub builder: *mut PreparseDataBuilder,
}

impl DataGatheringScope {
    #[inline]
    pub unsafe fn new(preparser: *mut PreParser) -> Self { Self { preparser, builder: ptr::null_mut() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).builder.is_null() {
            return;
        }
        Self::close(this);
    }
}

impl rt::Destroy for DataGatheringScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DataGatheringScope) { DataGatheringScope::destroy(this) }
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
    pub unsafe fn byte_data(&self) -> *mut *mut vector<u8, allocator<u8>> {
        &raw const self.zone_byte_data as *mut *mut vector<u8, allocator<u8>>
    }

    #[inline(always)]
    pub unsafe fn index(&self) -> *mut i32 { (&raw const self.zone_byte_data as *mut u8).add(8) as *mut i32 }
}

impl PreparseDataBuilderByteData {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { zone_byte_data: rt::room!(Vector<u8>), free_quarters_in_last_byte: 0 };
        *this.byte_data() = ptr::null_mut();
        *this.index() = 0;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseData {
    pub vptr: *const rt::Table,
}

impl ProducedPreparseData {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PRODUCED_PREPARSE_DATA_VTABLE) } }

    /// If there is data (if the Scope contains skippable inner functions), move
    /// the data into the heap and return a Handle to it; otherwise return a null
    /// MaybeHandle.
    #[inline(always)]
    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> {
        ((**(this as *const *const ProducedPreparseDataVtable)).serialize)(this, isolate)
    }

    /// If there is data (if the Scope contains skippable inner functions), move
    /// the data into the heap and return a Handle to it; otherwise return a null
    /// MaybeHandle.
    #[inline(always)]
    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        ((**(this as *const *const ProducedPreparseDataVtable)).serialize_2)(this, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut ProducedPreparseData, *mut Isolate) -> Handle<PreparseData>,
    pub serialize_2: unsafe fn(*mut ProducedPreparseData, *mut LocalIsolate) -> Handle<PreparseData>,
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

rt::forward!(ProducedPreparseData as Serialize<Isolate>: serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> = Self::serialize);
rt::forward!(ProducedPreparseData as Serialize<LocalIsolate>: serialize(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> = Self::serialize_local_isolate);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumedPreparseData {
    pub vptr: *const rt::Table,
}

impl ConsumedPreparseData {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConsumedPreparseDataVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn get_data_for_skippable_function(
        this: *mut Self,
        zone: *mut Zone,
        start_position: i32,
        end_position: *mut i32,
        num_parameters: *mut i32,
        function_length: *mut i32,
        num_inner_functions: *mut i32,
        uses_super_property: *mut bool,
        language_mode: *mut LanguageMode,
    ) -> *mut ProducedPreparseData {
        ((**(this as *const *const ConsumedPreparseDataVtable)).get_data_for_skippable_function)(
            this,
            zone,
            start_position,
            end_position,
            num_parameters,
            function_length,
            num_inner_functions,
            uses_super_property,
            language_mode,
        )
    }

    /// Restores the information needed for allocating the Scope's (and its
    /// subscopes') variables.
    #[inline(always)]
    pub unsafe fn restore_scope_allocation_data(
        this: *mut Self,
        scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        ((**(this as *const *const ConsumedPreparseDataVtable)).restore_scope_allocation_data)(
            this,
            scope,
            ast_value_factory,
            zone,
        )
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(CONSUMED_PREPARSE_DATA_VTABLE) } }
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
    pub restore_scope_allocation_data:
        unsafe fn(*mut ConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
}

pub static CONSUMED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ConsumedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConsumedPreparseDataVtable {
            destroy: ConsumedPreparseData::destroy,
            delete: |p0| unsafe {
                ConsumedPreparseData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_data_for_skippable_function: |p0, p1, p2, p3, p4, p5, p6, p7, p8| rt::pure_virtual(),
            restore_scope_allocation_data: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

rt::forward!(ConsumedPreparseData as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PreparseDataBuilder {
    //
    // Internal data format for the backing store of PreparseDataBuilder and
    // PreparseData::scope_data (on the heap):
    //
    // (Skippable function data:)
    // ------------------------------------
    // | scope_data_start (debug only)    |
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
        this: *mut Self,
        zone: *mut Zone,
        parent_builder: *mut Self,
        children_buffer: *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
    ) {
        (*this).parent = parent_builder;
        (*this).byte_data = PreparseDataBuilderByteData::new();
        (*this).children_buffer = ScopedList::new(children_buffer);
        (*this).function_scope = ptr::null_mut();
        (*this).function_length = -1;
        (*this).num_inner_functions = 0;
        (*this).num_inner_with_data = 0;
        (*this).bits = 0;
    }
}

impl DataGatheringScope {
    pub unsafe fn start(this: *mut Self, function_scope: *mut DeclarationScope) {
        let main_zone = ParserBase::main_zone(
            (*this).preparser
                as *const ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        );
        (*this).builder = Zone::make_preparse_data_builder(
            main_zone,
            main_zone,
            PreParser::preparse_data_builder((*this).preparser),
            PreParser::preparse_data_builder_buffer((*this).preparser),
        );
        PreParser::set_preparse_data_builder((*this).preparser, (*this).builder);
        DeclarationScope::set_preparse_data_builder(function_scope, (*this).builder);
    }

    pub unsafe fn close(this: *mut Self) {
        let parent = (*(*this).builder).parent;
        PreParser::set_preparse_data_builder((*this).preparser, parent);
        PreparseDataBuilder::finalize_children(
            (*this).builder,
            ParserBase::main_zone(
                (*this).preparser
                    as *const ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
        );
        if parent.is_null() {
            return;
        }
        if !PreparseDataBuilder::has_data_for_parent((*this).builder) {
            return;
        }
        PreparseDataBuilder::add_child(parent, (*this).builder);
    }
}

impl PreparseDataBuilderByteData {
    pub unsafe fn start(this: *mut Self, buffer: *mut vector<u8, allocator<u8>>) {
        // DCHECK(!is_finalized);
        *(*this).byte_data() = buffer;
        // DCHECK_EQ(byte_data->size(), 0);
        rt::dcheck!(*(*this).index() == 0);
    }

    pub unsafe fn finalize(this: *mut Self, zone: *mut Zone) {
        let raw_zone_data = Zone::allocate_array::<u8>(zone, *(*this).index() as usize);
        rt::memcpy(
            raw_zone_data as *mut rt::c_void,
            vector::data_mut(*(*this).byte_data()) as *const rt::c_void,
            *(*this).index() as usize,
        );
        vector::resize(*(*this).byte_data(), 0);
        (*this).zone_byte_data = Vector::with_data(raw_zone_data, *(*this).index() as usize);
    }

    pub unsafe fn reserve(this: *mut Self, bytes: usize) {
        // Make sure we have at least {bytes} capacity left in the buffer.
        // DCHECK_LE(length(), byte_data->size());
        let capacity = vector::size(*(*this).byte_data()).wrapping_sub(Self::length(this) as usize);
        if capacity >= bytes {
            return;
        }
        let delta = bytes.wrapping_sub(capacity);
        vector::<u8, allocator<u8>>::insert_str_usize(
            *(*this).byte_data(),
            __wrap_iter::from_ptr(vector::end_mut(*(*this).byte_data())),
            delta,
            &0,
        );
    }

    pub unsafe fn length(this: *const Self) -> i32 { *(*this).index() }

    pub unsafe fn add(this: *mut Self, byte: u8) {
        rt::dcheck!(0 <= *(*this).index());
        // DCHECK_LT(index, byte_data->size());
        *vector::index_mut(*(*this).byte_data(), {
            let p = (*this).index();
            let v = *p;
            *p = v.wrapping_add(1);
            v
        } as usize) = byte;
    }

    pub unsafe fn write_varint32(this: *mut Self, mut data: u32) {
        // See ValueSerializer::write_varint.
        loop {
            let mut next_byte = (data & 0x7F) as u8;
            data >>= 7;
            // Add continue bit.
            if data != 0 {
                next_byte |= 0x80;
            }
            Self::add(this, next_byte & 0xFF);
            if data == 0 {
                break;
            }
        }
        (*this).free_quarters_in_last_byte = 0;
    }

    pub unsafe fn write_uint8(this: *mut Self, data: u8) {
        // DCHECK(!is_finalized);
        Self::add(this, data);
        (*this).free_quarters_in_last_byte = 0;
    }

    pub unsafe fn write_quarter(this: *mut Self, data: u8) {
        // DCHECK(!is_finalized);
        rt::dcheck!(data <= 3);
        if (*this).free_quarters_in_last_byte == 0 {
            Self::add(this, 0);
            (*this).free_quarters_in_last_byte = 3;
        } else {
            (*this).free_quarters_in_last_byte = (*this).free_quarters_in_last_byte.wrapping_sub(1);
        }
        let shift_amount = (*this).free_quarters_in_last_byte.wrapping_mul(2);
        // DCHECK_EQ(byte_data->at(index - 1) & (3 << shift_amount), 0);
        *vector::index_mut(*(*this).byte_data(), (*(*this).index()).wrapping_sub(1) as usize) |=
            (data as i32).wrapping_shl(shift_amount as u32) as u8;
    }
}

impl DataGatheringScope {
    pub unsafe fn set_skippable_function(
        this: *mut Self,
        function_scope: *mut DeclarationScope,
        function_length: i32,
        num_inner_functions: i32,
    ) {
        rt::dcheck!((*(*this).builder).function_scope.is_null());
        (*(*this).builder).function_scope = function_scope;
        rt::dcheck!((*(*this).builder).num_inner_functions == 0);
        (*(*this).builder).function_length = function_length;
        (*(*this).builder).num_inner_functions = num_inner_functions;
        (*(*(*this).builder).parent).set_has_data(true);
    }
}

impl PreparseDataBuilder {
    pub unsafe fn has_inner_functions(this: *const Self) -> bool { !(*(*this).children()).empty() }

    pub unsafe fn has_data(this: *const Self) -> bool { !(*this).bailed_out_bit() && (*this).has_data_bit() }

    pub unsafe fn has_data_for_parent(this: *const Self) -> bool {
        Self::has_data(this) || !(*this).function_scope.is_null()
    }

    pub unsafe fn add_child(this: *mut Self, child: *mut Self) {
        // DCHECK(!finalized_children);
        <ScopedList<*mut Self>>::add(&raw mut (*this).children_buffer, child);
    }

    pub unsafe fn finalize_children(this: *mut Self, zone: *mut Zone) {
        // DCHECK(!finalized_children);
        let children = clone_vector(zone, ScopedList::to_const_vector(&raw const (*this).children_buffer));
        ScopedList::rewind(&raw mut (*this).children_buffer, 0);
        *(*this).children() = children;
    }

    pub unsafe fn scope_needs_data(scope: *mut Scope) -> bool {
        if Scope::is_function_scope(scope) {
            // Default constructors don't need data (they cannot contain inner functions
            // defined by the user). Other functions do.
            return !is_default_constructor(DeclarationScope::function_kind(Scope::as_declaration_scope_mut(scope)));
        }
        if !Scope::is_hidden(scope) {
            let range = Scope::locals(scope);
            let mut begin = ThreadedListBase::begin_mut(range);
            let end = ThreadedListBase::end_mut(range);
            while !begin.eq(end) {
                let var = *ThreadedListBaseIterator::deref(&raw mut begin);
                if is_serializable_variable_mode(Variable::mode(var)) {
                    return true;
                }
                ThreadedListBaseIterator::inc(&raw mut begin);
            }
        }
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            if Self::scope_needs_data(inner) {
                return true;
            }
            inner = Scope::sibling(inner);
        }
        false
    }

    pub unsafe fn save_data_for_skippable_function(this: *mut Self, builder: *mut Self) -> bool {
        let function_scope = (*builder).function_scope;
        // Start position is used for a sanity check when consuming the data, we could
        // remove it in the future if we're very pressed for space but it's been good
        // at catching bugs in the wild so far.
        PreparseDataBuilderByteData::write_varint32(
            &raw mut (*this).byte_data,
            Scope::start_position(function_scope as *const Scope) as u32,
        );
        PreparseDataBuilderByteData::write_varint32(
            &raw mut (*this).byte_data,
            Scope::end_position(function_scope as *const Scope) as u32,
        );
        let has_data = Self::has_data(builder);
        let length_equals_parameters = DeclarationScope::num_parameters(function_scope) == (*builder).function_length;
        let has_data_and_num_parameters = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(has_data)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(length_equals_parameters)
            | <BitField<u16, 2, 16>>::encode::<{ BIT_FIELD_SHIFT_2 }>(
                DeclarationScope::num_parameters(function_scope) as u16
            );
        PreparseDataBuilderByteData::write_varint32(&raw mut (*this).byte_data, has_data_and_num_parameters);
        if !length_equals_parameters {
            PreparseDataBuilderByteData::write_varint32(&raw mut (*this).byte_data, (*builder).function_length as u32);
        }
        PreparseDataBuilderByteData::write_varint32(&raw mut (*this).byte_data, (*builder).num_inner_functions as u32);
        let language_and_super =
            BitField::<LanguageMode, 0, 1, u8>::encode(Scope::language_mode(function_scope as *const Scope))
                | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(DeclarationScope::uses_super_property(
                    function_scope,
                ));
        PreparseDataBuilderByteData::write_quarter(&raw mut (*this).byte_data, language_and_super);
        has_data
    }

    /// Saves the information needed for allocating the Scope's (and its
    /// subscopes') variables.
    pub unsafe fn save_scope_allocation_data(this: *mut Self, scope: *mut DeclarationScope, parser: *mut Parser) {
        if !(*this).has_data_bit() {
            return;
        }
        rt::dcheck!(Self::has_inner_functions(this));
        PreparseDataBuilderByteData::start(&raw mut (*this).byte_data, Parser::preparse_data_buffer(parser));
        PreparseDataBuilderByteData::reserve(
            &raw mut (*this).byte_data,
            (*(*this).children()).size().wrapping_mul(PreparseByteDataConstants::SKIPPABLE_FUNCTION_MAX_DATA_SIZE),
        );
        // DCHECK(finalized_children);
        for builder in rt::each((*(*this).children()).begin(), (*(*this).children()).end()) {
            // Keep track of functions with inner data. {children} contains also the
            // builders that have no inner functions at all.
            if Self::save_data_for_skippable_function(this, *builder) {
                (*this).num_inner_with_data = (*this).num_inner_with_data.wrapping_add(1);
            }
        }
        // Don't save incomplete scope information when bailed out.
        if !(*this).bailed_out_bit() {
            if Self::scope_needs_data(scope as *mut Scope) {
                Self::save_data_for_scope(this, scope as *mut Scope);
            }
        }
        PreparseDataBuilderByteData::finalize(
            &raw mut (*this).byte_data,
            AstNodeFactory::zone(ParserBaseParser::factory(parser as *mut ParserBaseParser)),
        );
    }

    pub unsafe fn save_data_for_scope(this: *mut Self, scope: *mut Scope) {
        rt::dcheck!(Scope::end_position(scope) != NO_SOURCE_POSITION);
        rt::dcheck!(Self::scope_needs_data(scope));
        let scope_data_flags = BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(
            Scope::is_declaration_scope(scope)
                && DeclarationScope::sloppy_eval_can_extend_vars(Scope::as_declaration_scope_mut(scope)),
        ) | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Scope::inner_scope_calls_eval(scope),
        ) | BitField::<bool, 2, 1, u8>::encode::<{ BIT_FIELD_SHIFT_2 }>(
            Scope::is_function_scope(scope)
                && DeclarationScope::needs_private_name_context_chain_recalc(Scope::as_declaration_scope_mut(scope)),
        ) | BitField::<bool, 3, 1, u8>::encode::<{ BIT_FIELD_SHIFT_3 }>(
            Scope::is_class_scope(scope) && ClassScope::should_save_class_variable(Scope::as_class_scope_mut(scope)),
        );
        PreparseDataBuilderByteData::reserve(&raw mut (*this).byte_data, PreparseByteDataConstants::UINT8_SIZE);
        PreparseDataBuilderByteData::write_uint8(&raw mut (*this).byte_data, scope_data_flags);
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
            if !function.is_null() {
                Self::save_data_for_variable(this, function);
            }
        }
        let range = Scope::locals(scope);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let var = *ThreadedListBaseIterator::deref(&raw mut begin);
            if is_serializable_variable_mode(Variable::mode(var)) {
                Self::save_data_for_variable(this, var);
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        Self::save_data_for_inner_scopes(this, scope);
    }

    pub unsafe fn save_data_for_variable(this: *mut Self, var: *mut Variable) {
        let variable_data = BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(matches!(
            Variable::maybe_assigned(var),
            MaybeAssignedFlag::MaybeAssigned
        )) | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Variable::has_forced_context_allocation(var),
        );
        PreparseDataBuilderByteData::reserve(&raw mut (*this).byte_data, PreparseByteDataConstants::UINT8_SIZE);
        PreparseDataBuilderByteData::write_quarter(&raw mut (*this).byte_data, variable_data);
    }

    pub unsafe fn save_data_for_inner_scopes(this: *mut Self, scope: *mut Scope) {
        // Inner scopes are stored in the reverse order, but we'd like to write the
        // data in the logical order. There might be many inner scopes, so we don't
        // want to recurse here.
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            'next: {
                if Scope::is_skippable_function_scope(inner) {
                    // Don't save data about function scopes, since they'll have their own
                    // PreparseDataBuilder where their data is saved.
                    rt::dcheck!(
                        !DeclarationScope::preparse_data_builder(Scope::as_declaration_scope_mut(inner)).is_null()
                    );
                    break 'next;
                }
                if !Self::scope_needs_data(inner) {
                    break 'next;
                }
                Self::save_data_for_scope(this, inner);
            }
            inner = Scope::sibling(inner);
        }
    }
}

impl PreparseDataBuilderByteData {
    pub unsafe fn copy_to_heap(this: *mut Self, isolate: *mut Isolate, children_length: i32) -> Handle<PreparseData> {
        // DCHECK(is_finalized);
        let data_length = (*this).zone_byte_data.length();
        let data = FactoryBase::new_preparse_data::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            data_length,
            children_length,
        );
        PreparseData::copy_in(data.arrow().arrow(), 0, (*this).zone_byte_data.begin(), data_length);
        data
    }

    pub unsafe fn copy_to_local_heap(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        children_length: i32,
    ) -> Handle<PreparseData> {
        // DCHECK(is_finalized);
        let data_length = (*this).zone_byte_data.length();
        let data = FactoryBase::new_preparse_data::<LocalIsolate>(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            data_length,
            children_length,
        );
        PreparseData::copy_in(data.arrow().arrow(), 0, (*this).zone_byte_data.begin(), data_length);
        data
    }
}

impl PreparseDataBuilder {
    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> {
        rt::dcheck!(Self::has_data(this));
        // DCHECK(!ThisOrParentBailedOut());
        let data =
            PreparseDataBuilderByteData::copy_to_heap(&raw mut (*this).byte_data, isolate, (*this).num_inner_with_data);
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each((*(*this).children()).begin(), (*(*this).children()).end()) {
            if !Self::has_data(*builder) {
                continue;
            }
            let child_data = DirectHandle::from_handle(Self::serialize(*builder, isolate));
            PreparseData::set_child(
                data.arrow().arrow(),
                i,
                child_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        // DCHECK_EQ(i, data->children_length());
        data
    }

    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        rt::dcheck!(Self::has_data(this));
        // DCHECK(!ThisOrParentBailedOut());
        let data = PreparseDataBuilderByteData::copy_to_local_heap(
            &raw mut (*this).byte_data,
            isolate,
            (*this).num_inner_with_data,
        );
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each((*(*this).children()).begin(), (*(*this).children()).end()) {
            if !Self::has_data(*builder) {
                continue;
            }
            let child_data = DirectHandle::from_handle(Self::serialize_local_isolate(*builder, isolate));
            PreparseData::set_child(
                data.arrow().arrow(),
                i,
                child_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            i = i.wrapping_add(1);
        }
        // DCHECK_EQ(i, data->children_length());
        data
    }

    pub unsafe fn serialize_zone(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        rt::dcheck!(Self::has_data(this));
        // DCHECK(!ThisOrParentBailedOut());
        let data =
            PreparseDataBuilderByteData::copy_to_zone(&raw mut (*this).byte_data, zone, (*this).num_inner_with_data);
        let mut i: i32 = 0;
        // DCHECK(finalized_children);
        for builder in rt::each((*(*this).children()).begin(), (*(*this).children()).end()) {
            if !Self::has_data(*builder) {
                continue;
            }
            let child = Self::serialize_zone(*builder, zone);
            ZonePreparseData::set_child(data, i, child);
            i = i.wrapping_add(1);
        }
        rt::dcheck!(i == ZonePreparseData::children_length(data));
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseData {
    pub base: ProducedPreparseData,
    pub builder: *mut PreparseDataBuilder,
}

impl BuilderProducedPreparseData {
    #[inline]
    pub unsafe fn new(builder: *mut PreparseDataBuilder) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), builder };
        this.base.vptr = rt::table!(BUILDER_PRODUCED_PREPARSE_DATA_VTABLE);
        rt::dcheck!(PreparseDataBuilder::has_data(builder));
        this
    }

    #[inline]
    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> {
        PreparseDataBuilder::serialize((*this).builder, isolate)
    }

    #[inline]
    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        PreparseDataBuilder::serialize_local_isolate((*this).builder, isolate)
    }

    #[inline]
    pub unsafe fn serialize_zone(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        PreparseDataBuilder::serialize_zone((*this).builder, zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut BuilderProducedPreparseData, *mut Isolate) -> Handle<PreparseData>,
    pub serialize_2: unsafe fn(*mut BuilderProducedPreparseData, *mut LocalIsolate) -> Handle<PreparseData>,
    pub serialize_3: unsafe fn(*mut BuilderProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static BUILDER_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<BuilderProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BuilderProducedPreparseDataVtable {
            serialize: BuilderProducedPreparseData::serialize,
            serialize_2: BuilderProducedPreparseData::serialize_local_isolate,
            serialize_3: BuilderProducedPreparseData::serialize_zone,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data: Handle<PreparseData>,
}

impl OnHeapProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: Handle<PreparseData>) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data };
        this.base.vptr = rt::table!(ON_HEAP_PRODUCED_PREPARSE_DATA_VTABLE);
        this
    }

    #[inline]
    // DCHECK(!data.is_null());
    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> { (*this).data }

    #[inline]
    // DCHECK(!data.is_null());
    // DCHECK_IMPLIES(!isolate->is_main_thread(), isolate->heap()->ContainsLocalHandle(data.location()));
    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        (*this).data
    }

    #[inline]
    pub unsafe fn serialize_zone(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        // Not required.
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut OnHeapProducedPreparseData, *mut Isolate) -> Handle<PreparseData>,
    pub serialize_2: unsafe fn(*mut OnHeapProducedPreparseData, *mut LocalIsolate) -> Handle<PreparseData>,
    pub serialize_3: unsafe fn(*mut OnHeapProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static ON_HEAP_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<OnHeapProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OnHeapProducedPreparseDataVtable {
            serialize: OnHeapProducedPreparseData::serialize,
            serialize_2: OnHeapProducedPreparseData::serialize_local_isolate,
            serialize_3: OnHeapProducedPreparseData::serialize_zone,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data: *mut ZonePreparseData,
}

impl ZoneProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: *mut ZonePreparseData) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data };
        this.base.vptr = rt::table!(ZONE_PRODUCED_PREPARSE_DATA_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> {
        ZonePreparseData::serialize((*this).data, isolate)
    }

    #[inline]
    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        ZonePreparseData::serialize_local_isolate((*this).data, isolate)
    }

    #[inline]
    pub unsafe fn serialize_zone(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        let mut data = Vector::with_data(
            ZoneVector::data_mut(ZonePreparseData::byte_data((*this).data)),
            ZoneVector::size(ZonePreparseData::byte_data((*this).data)),
        );
        Zone::make_zone_preparse_data(zone, zone, &raw mut data, ZonePreparseData::children_length((*this).data))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseDataVtable {
    pub serialize: unsafe fn(*mut ZoneProducedPreparseData, *mut Isolate) -> Handle<PreparseData>,
    pub serialize_2: unsafe fn(*mut ZoneProducedPreparseData, *mut LocalIsolate) -> Handle<PreparseData>,
    pub serialize_3: unsafe fn(*mut ZoneProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

pub static ZONE_PRODUCED_PREPARSE_DATA_VTABLE: rt::Const<(rt::VTable<ZoneProducedPreparseDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneProducedPreparseDataVtable {
            serialize: ZoneProducedPreparseData::serialize,
            serialize_2: ZoneProducedPreparseData::serialize_local_isolate,
            serialize_3: ZoneProducedPreparseData::serialize_zone,
        },
    },));

impl ProducedPreparseData {
    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData in zone.
    pub unsafe fn for_(builder: *mut PreparseDataBuilder, zone: *mut Zone) -> *mut Self {
        Zone::make(zone, BuilderProducedPreparseData::new(builder)) as *mut Self
    }

    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData on the heap.
    pub unsafe fn for_preparse_data(data: Handle<PreparseData>, zone: *mut Zone) -> *mut Self {
        Zone::make(zone, OnHeapProducedPreparseData::new(data)) as *mut Self
    }

    /// Create a ProducedPreparseData which is a proxy for a previous
    /// produced PreparseData in zone.
    pub unsafe fn for_zone_preparse_data(data: *mut ZonePreparseData, zone: *mut Zone) -> *mut Self {
        Zone::make(zone, ZoneProducedPreparseData::new(data)) as *mut Self
    }
}

impl BaseConsumedPreparseData<Tagged<PreparseData>> {
    pub unsafe fn get_data_for_skippable_function(
        this: *mut Self,
        zone: *mut Zone,
        start_position: i32,
        end_position: *mut i32,
        num_parameters: *mut i32,
        function_length: *mut i32,
        num_inner_functions: *mut i32,
        uses_super_property: *mut bool,
        language_mode: *mut LanguageMode,
    ) -> *mut ProducedPreparseData {
        // The skippable function *must* be the next function in the data. Use the
        // start position as a sanity check.
        ReadingScope::new::<OnHeapConsumedPreparseData>(this);
        check!(
            (*(*this).scope_data.arrow())
                .has_remaining_bytes(PreparseByteDataConstants::SKIPPABLE_FUNCTION_MIN_DATA_SIZE),
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let start_position_from_data =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32((*this).scope_data.arrow());
        check_eq!(start_position, start_position_from_data, c"start_position == start_position_from_data");
        *end_position =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32((*this).scope_data.arrow());
        check_gt!(*end_position, start_position, c"*end_position > start_position");
        let has_data_and_num_parameters =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32((*this).scope_data.arrow()) as u32;
        let has_data =
            <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        *num_parameters = <BitField<u16, 2, 16>>::decode::<{ <BitField<u16, 2, 16>>::MASK_U16 }, { BIT_FIELD_SHIFT_2 }>(
            has_data_and_num_parameters,
        ) as i32;
        let length_equals_parameters =
            <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        if length_equals_parameters {
            *function_length = *num_parameters;
        } else {
            *function_length =
                BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32((*this).scope_data.arrow());
        }
        *num_inner_functions =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32((*this).scope_data.arrow());
        let language_and_super =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter((*this).scope_data.arrow());
        *language_mode = BitField::<LanguageMode, 0, 1, u8>::decode(language_and_super);
        *uses_super_property =
            BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(language_and_super);
        if !has_data {
            return ptr::null_mut();
        }
        // Retrieve the corresponding PreparseData and associate it to the
        // skipped function. If the skipped functions contains inner functions, those
        // can be skipped when the skipped function is eagerly parsed.
        let v = (*this).child_index;
        (*this).child_index = v.wrapping_add(1);
        OnHeapConsumedPreparseData::get_child_data(this as *mut OnHeapConsumedPreparseData, zone, v)
    }

    pub unsafe fn restore_scope_allocation_data(
        this: *mut Self,
        scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        // DCHECK_EQ(scope->scope_type(), ScopeType::FUNCTION_SCOPE);
        ReadingScope::new::<OnHeapConsumedPreparseData>(this);
        Self::restore_data_for_scope(this, scope as *mut Scope, ast_value_factory, zone);
        // Check that we consumed all scope data.
        // DCHECK_EQ(scope_data->remaining_bytes(), 0);
    }

    pub unsafe fn restore_data_for_scope(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::is_skipped_function(Scope::as_declaration_scope_mut(scope))
        {
            return;
        }
        // It's possible that scope is not present in the data at all (since PreParser
        // doesn't create the corresponding scope). In this case, the Scope won't
        // contain any variables for which we need the data.
        if !PreparseDataBuilder::scope_needs_data(scope) {
            return;
        }
        // scope_type is stored only in debug mode.
        // DCHECK_EQ(scope_data->read_uint8(), scope->scope_type());
        check!(
            (*(*this).scope_data.arrow()).has_remaining_bytes(PreparseByteDataConstants::UINT8_SIZE),
            c"scope_data_->HasRemainingBytes(ByteData::kUint8Size)"
        );
        let scope_data_flags =
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8((*this).scope_data.arrow()) as u32;
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            Scope::record_eval_call(scope);
        }
        if BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            Scope::record_inner_scope_eval_call(scope);
        }
        if BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            DeclarationScope::record_needs_private_name_context_chain_recalc(Scope::as_declaration_scope_mut(scope));
        }
        if BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            let mut var = ClassScope::class_variable(Scope::as_class_scope_mut(scope));
            // An anonymous class whose class variable needs to be saved might not
            // have the class variable created during reparse since we skip parsing
            // the inner scopes that contain potential access to static private
            // methods. So create it now.
            if var.is_null() {
                // DCHECK(scope->as_class_scope()->is_anonymous_class());
                var = ClassScope::declare_class_variable(
                    Scope::as_class_scope_mut(scope),
                    ast_value_factory,
                    AstValueFactory::empty_string(ast_value_factory),
                    NO_SOURCE_POSITION,
                );
                let mut factory = AstNodeFactory::new(ast_value_factory, zone);
                let declaration =
                    AstNodeFactory::new_variable_declaration(&raw mut factory, NO_SOURCE_POSITION) as *mut Declaration;
                ThreadedListBase::add(Scope::declarations(scope), declaration);
                Declaration::set_var(declaration, var);
            }
            Variable::set_is_used(var);
            Variable::force_context_allocation(var);
            Variable::set_maybe_assigned(var);
            ClassScope::set_should_save_class_variable(Scope::as_class_scope_mut(scope));
        }
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
            if !function.is_null() {
                Self::restore_data_for_variable(this, function);
            }
        }
        let range = Scope::locals(scope);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let mut var = *ThreadedListBaseIterator::deref(&raw mut begin);
            if is_serializable_variable_mode(Variable::mode(var)) {
                Self::restore_data_for_variable(this, var);
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        Self::restore_data_for_inner_scopes(this, scope, ast_value_factory, zone);
    }
}

impl BaseConsumedPreparseData<ZoneVectorWrapper> {
    pub unsafe fn get_data_for_skippable_function(
        this: *mut Self,
        zone: *mut Zone,
        start_position: i32,
        end_position: *mut i32,
        num_parameters: *mut i32,
        function_length: *mut i32,
        num_inner_functions: *mut i32,
        uses_super_property: *mut bool,
        language_mode: *mut LanguageMode,
    ) -> *mut ProducedPreparseData {
        // The skippable function *must* be the next function in the data. Use the
        // start position as a sanity check.
        ReadingScope::new::<ZoneConsumedPreparseData>(this);
        check!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::has_remaining_bytes(
                (*this).scope_data.arrow(),
                PreparseByteDataConstants::SKIPPABLE_FUNCTION_MIN_DATA_SIZE
            ),
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let start_position_from_data =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32((*this).scope_data.arrow());
        check_eq!(start_position, start_position_from_data, c"start_position == start_position_from_data");
        *end_position =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32((*this).scope_data.arrow());
        check_gt!(*end_position, start_position, c"*end_position > start_position");
        let has_data_and_num_parameters =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32((*this).scope_data.arrow()) as u32;
        let has_data =
            <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        *num_parameters = <BitField<u16, 2, 16>>::decode::<{ <BitField<u16, 2, 16>>::MASK_U16 }, { BIT_FIELD_SHIFT_2 }>(
            has_data_and_num_parameters,
        ) as i32;
        let length_equals_parameters =
            <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(has_data_and_num_parameters);
        if length_equals_parameters {
            *function_length = *num_parameters;
        } else {
            *function_length =
                BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32((*this).scope_data.arrow());
        }
        *num_inner_functions =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32((*this).scope_data.arrow());
        let language_and_super =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter((*this).scope_data.arrow());
        *language_mode = BitField::<LanguageMode, 0, 1, u8>::decode(language_and_super);
        *uses_super_property =
            BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(language_and_super);
        if !has_data {
            return ptr::null_mut();
        }
        // Retrieve the corresponding PreparseData and associate it to the
        // skipped function. If the skipped functions contains inner functions, those
        // can be skipped when the skipped function is eagerly parsed.
        let v = (*this).child_index;
        (*this).child_index = v.wrapping_add(1);
        ZoneConsumedPreparseData::get_child_data(this as *mut ZoneConsumedPreparseData, zone, v)
    }

    pub unsafe fn restore_scope_allocation_data(
        this: *mut Self,
        scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        // DCHECK_EQ(scope->scope_type(), ScopeType::FUNCTION_SCOPE);
        ReadingScope::new::<ZoneConsumedPreparseData>(this);
        Self::restore_data_for_scope(this, scope as *mut Scope, ast_value_factory, zone);
        // Check that we consumed all scope data.
        // DCHECK_EQ(scope_data->remaining_bytes(), 0);
    }

    pub unsafe fn restore_data_for_scope(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::is_skipped_function(Scope::as_declaration_scope_mut(scope))
        {
            return;
        }
        // It's possible that scope is not present in the data at all (since PreParser
        // doesn't create the corresponding scope). In this case, the Scope won't
        // contain any variables for which we need the data.
        if !PreparseDataBuilder::scope_needs_data(scope) {
            return;
        }
        // scope_type is stored only in debug mode.
        // DCHECK_EQ(scope_data->read_uint8(), scope->scope_type());
        check!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::has_remaining_bytes(
                (*this).scope_data.arrow(),
                PreparseByteDataConstants::UINT8_SIZE
            ),
            c"scope_data_->HasRemainingBytes(ByteData::kUint8Size)"
        );
        let scope_data_flags =
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8((*this).scope_data.arrow()) as u32;
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            Scope::record_eval_call(scope);
        }
        if BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            Scope::record_inner_scope_eval_call(scope);
        }
        if BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            DeclarationScope::record_needs_private_name_context_chain_recalc(Scope::as_declaration_scope_mut(scope));
        }
        if BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(scope_data_flags as u8) {
            let mut var = ClassScope::class_variable(Scope::as_class_scope_mut(scope));
            // An anonymous class whose class variable needs to be saved might not
            // have the class variable created during reparse since we skip parsing
            // the inner scopes that contain potential access to static private
            // methods. So create it now.
            if var.is_null() {
                // DCHECK(scope->as_class_scope()->is_anonymous_class());
                var = ClassScope::declare_class_variable(
                    Scope::as_class_scope_mut(scope),
                    ast_value_factory,
                    AstValueFactory::empty_string(ast_value_factory),
                    NO_SOURCE_POSITION,
                );
                let mut factory = AstNodeFactory::new(ast_value_factory, zone);
                let declaration =
                    AstNodeFactory::new_variable_declaration(&raw mut factory, NO_SOURCE_POSITION) as *mut Declaration;
                ThreadedListBase::add(Scope::declarations(scope), declaration);
                Declaration::set_var(declaration, var);
            }
            Variable::set_is_used(var);
            Variable::force_context_allocation(var);
            Variable::set_maybe_assigned(var);
            ClassScope::set_should_save_class_variable(Scope::as_class_scope_mut(scope));
        }
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
            if !function.is_null() {
                Self::restore_data_for_variable(this, function);
            }
        }
        let range = Scope::locals(scope);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let mut var = *ThreadedListBaseIterator::deref(&raw mut begin);
            if is_serializable_variable_mode(Variable::mode(var)) {
                Self::restore_data_for_variable(this, var);
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        Self::restore_data_for_inner_scopes(this, scope, ast_value_factory, zone);
    }
}

rt::forward!(BaseConsumedPreparseData<Tagged<PreparseData>> as RestoreDataForScope: restore_data_for_scope(this: *mut Self, scope: *mut Scope, ast_value_factory: *mut AstValueFactory, zone: *mut Zone) = Self::restore_data_for_scope);
rt::forward!(BaseConsumedPreparseData<ZoneVectorWrapper> as RestoreDataForScope: restore_data_for_scope(this: *mut Self, scope: *mut Scope, ast_value_factory: *mut AstValueFactory, zone: *mut Zone) = Self::restore_data_for_scope);

pub trait ReadQuarter: Sized {
    unsafe fn read_quarter(this: *mut Self) -> u8;
}

impl<Data: Copy> BaseConsumedPreparseData<Data> {
    pub unsafe fn restore_data_for_variable(this: *mut Self, var: *mut Variable)
    where
        BaseConsumedPreparseDataByteData<Data>: ReadQuarter,
    {
        let variable_data =
            <BaseConsumedPreparseDataByteData<Data> as ReadQuarter>::read_quarter((*this).scope_data.arrow());
        if BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(variable_data) {
            Variable::set_maybe_assigned_2(var);
        }
        if BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(variable_data) {
            Variable::set_is_used(var);
            Variable::force_context_allocation(var);
        }
    }

    pub unsafe fn restore_data_for_inner_scopes(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) where
        Self: RestoreDataForScope,
    {
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            <Self as RestoreDataForScope>::restore_data_for_scope(this, inner, ast_value_factory, zone);
            inner = Scope::sibling(inner);
        }
    }
}

pub trait RestoreDataForScope: Sized {
    unsafe fn restore_data_for_scope(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    );
}

impl OnHeapConsumedPreparseData {
    pub unsafe fn get_scope_data(this: *mut Self) -> Tagged<PreparseData> { (*this).data.deref() }
}

rt::forward!(OnHeapConsumedPreparseData as GetScopeData<Tagged<PreparseData>>: get_scope_data(this: *mut Self) -> Tagged<PreparseData> = Self::get_scope_data);

impl OnHeapConsumedPreparseData {
    pub unsafe fn get_child_data(this: *mut Self, zone: *mut Zone, index: i32) -> *mut ProducedPreparseData {
        let child_data_handle = Handle::with_object_local_isolate(
            PreparseData::get_child((*this).data.arrow().arrow(), index),
            (*this).isolate,
        );
        ProducedPreparseData::for_preparse_data(child_data_handle, zone)
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut LocalIsolate, data: Handle<PreparseData>) {
        *(this as *mut BaseConsumedPreparseData<Tagged<PreparseData>>) =
            BaseConsumedPreparseData::<Tagged<PreparseData>>::new();
        (*this).base.base.vptr = rt::table!(ON_HEAP_CONSUMED_PREPARSE_DATA_VTABLE);
        (*this).isolate = isolate;
        (*this).data = data;
        rt::dcheck!(!isolate.is_null());
        // DCHECK(is_preparse_data(*data));
        // DCHECK(VerifyDataStart());
    }
}

impl ZonePreparseData {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, byte_data: *mut Vector<u8>, children_length: i32) {
        (*this).byte_data = ZoneVector::with_first_ptr((*byte_data).begin(), (*byte_data).end(), zone);
        (*this).children = ZoneVector::with_size_usize_zone(children_length as usize, zone);
    }

    pub unsafe fn serialize(this: *mut Self, isolate: *mut Isolate) -> Handle<PreparseData> {
        let data_size = ZoneVector::size(Self::byte_data(this)) as i32;
        let child_data_length = Self::children_length(this);
        let result = FactoryBase::new_preparse_data::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            data_size,
            child_data_length,
        );
        PreparseData::copy_in(result.arrow().arrow(), 0, ZoneVector::data_mut(Self::byte_data(this)), data_size);
        for i in 0..child_data_length {
            let child = Self::get_child(this, i);
            rt::dcheck!(!child.is_null());
            let child_data = DirectHandle::from_handle(Self::serialize(child, isolate));
            PreparseData::set_child(
                result.arrow().arrow(),
                i,
                child_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        result
    }

    pub unsafe fn serialize_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<PreparseData> {
        let data_size = ZoneVector::size(Self::byte_data(this)) as i32;
        let child_data_length = Self::children_length(this);
        let result = FactoryBase::new_preparse_data::<LocalIsolate>(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            data_size,
            child_data_length,
        );
        PreparseData::copy_in(result.arrow().arrow(), 0, ZoneVector::data_mut(Self::byte_data(this)), data_size);
        for i in 0..child_data_length {
            let child = Self::get_child(this, i);
            rt::dcheck!(!child.is_null());
            let child_data = DirectHandle::from_handle(Self::serialize_local_isolate(child, isolate));
            PreparseData::set_child(
                result.arrow().arrow(),
                i,
                child_data.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        result
    }
}

impl ZoneConsumedPreparseData {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, data: *mut ZonePreparseData) {
        *(this as *mut BaseConsumedPreparseData<ZoneVectorWrapper>) =
            BaseConsumedPreparseData::<ZoneVectorWrapper>::new();
        (*this).base.base.vptr = rt::table!(ZONE_CONSUMED_PREPARSE_DATA_VTABLE);
        (*this).data = data;
        (*this).scope_data_wrapper = ZoneVectorWrapper::with_data(ZonePreparseData::byte_data((*this).data));
        // DCHECK(VerifyDataStart());
    }

    pub unsafe fn get_scope_data(this: *mut Self) -> ZoneVectorWrapper { (*this).scope_data_wrapper }
}

rt::forward!(ZoneConsumedPreparseData as GetScopeData<ZoneVectorWrapper>: get_scope_data(this: *mut Self) -> ZoneVectorWrapper = Self::get_scope_data);

impl ZoneConsumedPreparseData {
    pub unsafe fn get_child_data(this: *mut Self, zone: *mut Zone, child_index: i32) -> *mut ProducedPreparseData {
        check_gt!(
            ZonePreparseData::children_length((*this).data),
            child_index,
            c"data_->children_length() > child_index"
        );
        let child_data = ZonePreparseData::get_child((*this).data, child_index);
        if child_data.is_null() {
            return ptr::null_mut();
        }
        ProducedPreparseData::for_zone_preparse_data(child_data, zone)
    }
}

impl ConsumedPreparseData {
    pub unsafe fn for_(isolate: *mut Isolate, data: Handle<PreparseData>) -> unique_ptr<Self, default_delete<Self>> {
        Self::for_local_isolate(Isolate::main_thread_local_isolate(isolate), data)
    }

    // DCHECK(!data.is_null());
    pub unsafe fn for_local_isolate(
        isolate: *mut LocalIsolate,
        data: Handle<PreparseData>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_on_heap_consumed_preparse_data(
            &mut rt::scoped(make_unique_on_heap_consumed_preparse_data(isolate, data)).0,
        )
    }

    /// Creates a ConsumedPreparseData representing the data of an off-heap
    /// ZonePreparseData |data|.
    pub unsafe fn for_zone(zone: *mut Zone, data: *mut ZonePreparseData) -> unique_ptr<Self, default_delete<Self>> {
        if data.is_null() {
            return unique_ptr::new();
        }
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr_zone_consumed_preparse_data(
            &mut rt::scoped(make_unique_zone_consumed_preparse_data(zone, data)).0,
        )
    }
}

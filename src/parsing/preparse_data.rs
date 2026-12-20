// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparse-data.cc, src/parsing/preparse-data.h

use crate::src::ast::ast::{AstNodeFactory, Declaration};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{ClassScope, DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_LanguageMode_0_1_u8, BitField_bool_0_1, BitField_bool_0_1_u8, BitField_bool_1_1, BitField_bool_1_1_u8,
    BitField_bool_2_1_u8, BitField_bool_3_1_u8, BitField_u16_2_16,
};
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Variable_EmptyBase,
    ThreadedListBase_Variable_EmptyBase_Iterator_,
};
use crate::src::base::vector::{Vector_PreparseDataBuilder_ptr, Vector_u8};
use crate::src::common::globals::{IsSerializableVariableMode, LanguageMode, kMaybeAssigned, kNoSourcePosition};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_31b3, make_unique_4f4a, unique_ptr_ConsumedPreparseData};
use crate::src::copies::lib::__vector::vector::{vector_u8, vector_void_ptr};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle_PreparseData, Handle_PreparseData};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::objects::function_kind::IsDefaultConstructor;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::PreparseData;
use crate::src::objects::tagged::Tagged_PreparseData;
use crate::src::parsing::parser::Parser;
use crate::src::parsing::parser_base::{ParserBase_Parser, ParserBase_PreParser};
use crate::src::parsing::preparse_data_impl::{
    BaseConsumedPreparseData_Tagged_PreparseData, BaseConsumedPreparseData_Tagged_PreparseData_ByteData,
    BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope, BaseConsumedPreparseData_ZoneVectorWrapper,
    BaseConsumedPreparseData_ZoneVectorWrapper_ByteData,
    BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope, OnHeapConsumedPreparseData,
    OnHeapConsumedPreparseData_VTABLE, ZoneConsumedPreparseData, ZoneConsumedPreparseData_VTABLE, ZonePreparseData,
    ZoneVectorWrapper,
};
use crate::src::parsing::preparser::PreParser;
use crate::src::utils::scoped_list::ScopedList_PreparseDataBuilder_ptr_void_ptr;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector_ZonePreparseData_ptr, ZoneVector_u8};
use crate::src::zone::zone_utils::CloneVector_PreparseDataBuilder_ptr;

impl PreparseDataBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        parent_builder: *mut Self,
        children_buffer: *mut vector_void_ptr,
    ) {
        (*this).parent_ = parent_builder;
        (*this).byte_data_ = PreparseDataBuilder_ByteData::new();
        (*this).children_buffer_ = ScopedList_PreparseDataBuilder_ptr_void_ptr::new(children_buffer);
        (*this).function_scope_ = std::ptr::null_mut::<DeclarationScope>();
        (*this).function_length_ = -1;
        (*this).num_inner_functions_ = 0;
        (*this).num_inner_with_data_ = 0;
        (*this).bits = 0;
    }
}

impl PreparseDataBuilder_DataGatheringScope {
    pub unsafe fn Start(this: *mut Self, function_scope: *mut DeclarationScope) {
        let mut main_zone = ParserBase_PreParser::main_zone((*this).preparser_ as *const ParserBase_PreParser);
        (*this).builder_ = Zone::New_4a99(
            main_zone,
            &raw mut main_zone,
            &mut PreParser::preparse_data_builder((*this).preparser_),
            &mut PreParser::preparse_data_builder_buffer((*this).preparser_),
        );
        PreParser::set_preparse_data_builder((*this).preparser_, (*this).builder_);
        DeclarationScope::set_preparse_data_builder(function_scope, (*this).builder_);
    }

    pub unsafe fn Close(this: *mut Self) {
        let parent = (*(*this).builder_).parent_;
        PreParser::set_preparse_data_builder((*this).preparser_, parent);
        PreparseDataBuilder::FinalizeChildren(
            (*this).builder_,
            ParserBase_PreParser::main_zone((*this).preparser_ as *const ParserBase_PreParser),
        );
        if parent.is_null() {
            return;
        }
        if !PreparseDataBuilder::HasDataForParent((*this).builder_) {
            return;
        }
        PreparseDataBuilder::AddChild(parent, (*this).builder_);
    }
}

impl PreparseDataBuilder_ByteData {
    pub unsafe fn Start(this: *mut Self, buffer: *mut vector_u8) { *(*this).byte_data_() = buffer; }

    pub unsafe fn Finalize(this: *mut Self, zone: *mut Zone) {
        let raw_zone_data = Zone::AllocateArray_u8_RawPreparseData(zone, *(*this).index_() as usize);
        rt::memcpy(
            raw_zone_data as *mut rt::c_void,
            vector_u8::data(*(*this).byte_data_()) as *const rt::c_void,
            *(*this).index_() as usize,
        );
        vector_u8::resize(*(*this).byte_data_(), 0);
        (*this).zone_byte_data_ = Vector_u8::new_u8_ptr(raw_zone_data, *(*this).index_() as usize);
    }

    pub unsafe fn Reserve(this: *mut Self, bytes: usize) {
        let capacity: usize = vector_u8::size(*(*this).byte_data_()).wrapping_sub(Self::length(this) as usize);
        if capacity >= bytes {
            return;
        }
        let delta: usize = bytes.wrapping_sub(capacity);
        vector_u8::insert_usize(
            *(*this).byte_data_(),
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(*(*this).byte_data_())),
            delta,
            &0,
        );
    }

    pub unsafe fn length(this: *const Self) -> i32 { *(*this).index_() }

    pub unsafe fn Add(this: *mut Self, byte: u8) {
        *vector_u8::op_index(*(*this).byte_data_(), {
            let p_1 = (*this).index_();
            let v_2 = *p_1;
            *p_1 = v_2.wrapping_add(1);
            v_2
        } as usize) = byte;
    }

    pub unsafe fn WriteVarint32(this: *mut Self, mut data: u32) {
        // See ValueSerializer::WriteVarint.
        loop {
            let mut next_byte = (data & 0x7F) as u8;
            data >>= 7;
            // Add continue bit.
            if data != 0 {
                next_byte |= 0x80;
            }
            Self::Add(this, next_byte & 0xFF);
            if data == 0 {
                break;
            }
        }
        (*this).free_quarters_in_last_byte_ = 0;
    }

    pub unsafe fn WriteUint8(this: *mut Self, data: u8) {
        Self::Add(this, data);
        (*this).free_quarters_in_last_byte_ = 0;
    }

    pub unsafe fn WriteQuarter(this: *mut Self, data: u8) {
        if (*this).free_quarters_in_last_byte_ == 0 {
            Self::Add(this, 0);
            (*this).free_quarters_in_last_byte_ = 3;
        } else {
            (*this).free_quarters_in_last_byte_ = (*this).free_quarters_in_last_byte_.wrapping_sub(1);
        }
        let shift_amount: u8 = (*this).free_quarters_in_last_byte_.wrapping_mul(2);
        *vector_u8::op_index(*(*this).byte_data_(), (*(*this).index_()).wrapping_sub(1) as usize) |=
            (data as i32).wrapping_shl(shift_amount as u32) as u8;
    }
}

impl PreparseDataBuilder_DataGatheringScope {
    pub unsafe fn SetSkippableFunction(
        this: *mut Self,
        function_scope: *mut DeclarationScope,
        function_length: i32,
        num_inner_functions: i32,
    ) {
        (*(*this).builder_).function_scope_ = function_scope;
        (*(*this).builder_).function_length_ = function_length;
        (*(*this).builder_).num_inner_functions_ = num_inner_functions;
        (*(*(*this).builder_).parent_).set_has_data_(true);
    }
}

impl PreparseDataBuilder {
    pub unsafe fn HasInnerFunctions(this: *const Self) -> bool { !(*(*this).children_()).empty() }

    pub unsafe fn HasData(this: *const Self) -> bool { !(*this).bailed_out_() && (*this).has_data_() }

    pub unsafe fn HasDataForParent(this: *const Self) -> bool {
        Self::HasData(this) || !(*this).function_scope_.is_null()
    }

    pub unsafe fn AddChild(this: *mut Self, child: *mut Self) {
        ScopedList_PreparseDataBuilder_ptr_void_ptr::Add(&raw mut (*this).children_buffer_, child);
    }

    pub unsafe fn FinalizeChildren(this: *mut Self, zone: *mut Zone) {
        let children = CloneVector_PreparseDataBuilder_ptr(
            zone,
            ScopedList_PreparseDataBuilder_ptr_void_ptr::ToConstVector(&raw const (*this).children_buffer_),
        );
        ScopedList_PreparseDataBuilder_ptr_void_ptr::Rewind(&raw mut (*this).children_buffer_, 0);
        *(*this).children_() = children;
    }

    pub unsafe fn ScopeNeedsData(scope: *mut Scope) -> bool {
        if Scope::is_function_scope(scope) {
            // Default constructors don't need data (they cannot contain inner functions
            // defined by the user). Other functions do.
            return !IsDefaultConstructor(DeclarationScope::function_kind(Scope::AsDeclarationScope(scope)));
        }
        if !Scope::is_hidden(scope) {
            let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
            let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                if IsSerializableVariableMode(Variable::mode(var)) {
                    return true;
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            if Self::ScopeNeedsData(inner) {
                return true;
            }
            inner = Scope::sibling(inner);
        }
        false
    }

    pub unsafe fn SaveDataForSkippableFunction(this: *mut Self, builder: *mut Self) -> bool {
        let function_scope = (*builder).function_scope_;
        // Start position is used for a sanity check when consuming the data, we could
        // remove it in the future if we're very pressed for space but it's been good
        // at catching bugs in the wild so far.
        PreparseDataBuilder_ByteData::WriteVarint32(
            &raw mut (*this).byte_data_,
            Scope::start_position(function_scope as *const Scope) as u32,
        );
        PreparseDataBuilder_ByteData::WriteVarint32(
            &raw mut (*this).byte_data_,
            Scope::end_position(function_scope as *const Scope) as u32,
        );
        let has_data = Self::HasData(builder);
        let length_equals_parameters: bool =
            DeclarationScope::num_parameters(function_scope) == (*builder).function_length_;
        let has_data_and_num_parameters: u32 = BitField_bool_0_1::encode(has_data)
            | BitField_bool_1_1::encode(length_equals_parameters)
            | BitField_u16_2_16::encode(DeclarationScope::num_parameters(function_scope) as u16);
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut (*this).byte_data_, has_data_and_num_parameters);
        if !length_equals_parameters {
            PreparseDataBuilder_ByteData::WriteVarint32(
                &raw mut (*this).byte_data_,
                (*builder).function_length_ as u32,
            );
        }
        PreparseDataBuilder_ByteData::WriteVarint32(
            &raw mut (*this).byte_data_,
            (*builder).num_inner_functions_ as u32,
        );
        let language_and_super: u8 =
            BitField_LanguageMode_0_1_u8::encode(Scope::language_mode(function_scope as *const Scope))
                | BitField_bool_1_1_u8::encode(DeclarationScope::uses_super_property(function_scope));
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut (*this).byte_data_, language_and_super);
        has_data
    }

    pub unsafe fn SaveScopeAllocationData(this: *mut Self, scope: *mut DeclarationScope, parser: *mut Parser) {
        if !(*this).has_data_() {
            return;
        }
        PreparseDataBuilder_ByteData::Start(&raw mut (*this).byte_data_, Parser::preparse_data_buffer(parser));
        PreparseDataBuilder_ByteData::Reserve(
            &raw mut (*this).byte_data_,
            (*(*this).children_()).size().wrapping_mul(PreparseByteDataConstants::kSkippableFunctionMaxDataSize),
        );
        for builder in rt::each((*(*this).children_()).begin(), (*(*this).children_()).end()) {
            // Keep track of functions with inner data. {children_} contains also the
            // builders that have no inner functions at all.
            if Self::SaveDataForSkippableFunction(this, *builder) {
                (*this).num_inner_with_data_ = (*this).num_inner_with_data_.wrapping_add(1);
            }
        }
        // Don't save incomplete scope information when bailed out.
        if !(*this).bailed_out_() {
            if Self::ScopeNeedsData(scope as *mut Scope) {
                Self::SaveDataForScope(this, scope as *mut Scope);
            }
        }
        PreparseDataBuilder_ByteData::Finalize(
            &raw mut (*this).byte_data_,
            AstNodeFactory::zone(ParserBase_Parser::factory(parser as *mut ParserBase_Parser)),
        );
    }

    pub unsafe fn SaveDataForScope(this: *mut Self, scope: *mut Scope) {
        let scope_data_flags: u8 = BitField_bool_0_1_u8::encode(
            Scope::is_declaration_scope(scope)
                && DeclarationScope::sloppy_eval_can_extend_vars(Scope::AsDeclarationScope(scope)),
        ) | BitField_bool_1_1_u8::encode(Scope::inner_scope_calls_eval(scope))
            | BitField_bool_2_1_u8::encode(
                Scope::is_function_scope(scope)
                    && DeclarationScope::needs_private_name_context_chain_recalc(Scope::AsDeclarationScope(scope)),
            )
            | BitField_bool_3_1_u8::encode(
                Scope::is_class_scope(scope) && ClassScope::should_save_class_variable(Scope::AsClassScope(scope)),
            );
        PreparseDataBuilder_ByteData::Reserve(&raw mut (*this).byte_data_, PreparseByteDataConstants::kUint8Size);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut (*this).byte_data_, scope_data_flags);
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
            if !function.is_null() {
                Self::SaveDataForVariable(this, function);
            }
        }
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if IsSerializableVariableMode(Variable::mode(var)) {
                Self::SaveDataForVariable(this, var);
            }
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        Self::SaveDataForInnerScopes(this, scope);
    }

    pub unsafe fn SaveDataForVariable(this: *mut Self, var: *mut Variable) {
        let variable_data: u8 = BitField_bool_0_1_u8::encode(Variable::maybe_assigned(var) == kMaybeAssigned)
            | BitField_bool_1_1_u8::encode(Variable::has_forced_context_allocation(var));
        PreparseDataBuilder_ByteData::Reserve(&raw mut (*this).byte_data_, PreparseByteDataConstants::kUint8Size);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut (*this).byte_data_, variable_data);
    }

    pub unsafe fn SaveDataForInnerScopes(this: *mut Self, scope: *mut Scope) {
        // Inner scopes are stored in the reverse order, but we'd like to write the
        // data in the logical order. There might be many inner scopes, so we don't
        // want to recurse here.
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            'next: {
                if Scope::IsSkippableFunctionScope(inner) {
                    break 'next;
                }
                if !Self::ScopeNeedsData(inner) {
                    break 'next;
                }
                Self::SaveDataForScope(this, inner);
            }
            inner = Scope::sibling(inner);
        }
    }
}

impl PreparseDataBuilder_ByteData {
    pub unsafe fn CopyToHeap(this: *mut Self, isolate: *mut Isolate, children_length: i32) -> Handle_PreparseData {
        let data_length: i32 = (*this).zone_byte_data_.length();
        let data = FactoryBase_Factory::NewPreparseData(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            data_length,
            children_length,
        );
        PreparseData::copy_in(data.op_arrow().op_arrow(), 0, (*this).zone_byte_data_.begin(), data_length);
        data
    }

    pub unsafe fn CopyToLocalHeap(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        children_length: i32,
    ) -> Handle_PreparseData {
        let data_length: i32 = (*this).zone_byte_data_.length();
        let data = FactoryBase_LocalFactory::NewPreparseData(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            data_length,
            children_length,
        );
        PreparseData::copy_in(data.op_arrow().op_arrow(), 0, (*this).zone_byte_data_.begin(), data_length);
        data
    }
}

impl PreparseDataBuilder {
    pub unsafe fn Serialize_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) -> Handle_PreparseData {
        let data = PreparseDataBuilder_ByteData::CopyToHeap(
            &raw mut (*this).byte_data_,
            isolate,
            (*this).num_inner_with_data_,
        );
        let mut i: i32 = 0;
        for builder in rt::each((*(*this).children_()).begin(), (*(*this).children_()).end()) {
            if !Self::HasData(*builder) {
                continue;
            }
            let child_data =
                DirectHandle_PreparseData::new_PreparseData(Self::Serialize_Isolate_ptr(*builder, isolate));
            PreparseData::set_child(data.op_arrow().op_arrow(), i, child_data.op_deref(), UPDATE_WRITE_BARRIER);
            i = i.wrapping_add(1);
        }
        data
    }

    pub unsafe fn Serialize_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_PreparseData {
        let data = PreparseDataBuilder_ByteData::CopyToLocalHeap(
            &raw mut (*this).byte_data_,
            isolate,
            (*this).num_inner_with_data_,
        );
        let mut i: i32 = 0;
        for builder in rt::each((*(*this).children_()).begin(), (*(*this).children_()).end()) {
            if !Self::HasData(*builder) {
                continue;
            }
            let child_data =
                DirectHandle_PreparseData::new_PreparseData(Self::Serialize_LocalIsolate_ptr(*builder, isolate));
            PreparseData::set_child(data.op_arrow().op_arrow(), i, child_data.op_deref(), UPDATE_WRITE_BARRIER);
            i = i.wrapping_add(1);
        }
        data
    }

    pub unsafe fn Serialize(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        let data =
            PreparseDataBuilder_ByteData::CopyToZone(&raw mut (*this).byte_data_, zone, (*this).num_inner_with_data_);
        let mut i: i32 = 0;
        for builder in rt::each((*(*this).children_()).begin(), (*(*this).children_()).end()) {
            if !Self::HasData(*builder) {
                continue;
            }
            let child = Self::Serialize(*builder, zone);
            ZonePreparseData::set_child(data, i, child);
            i = i.wrapping_add(1);
        }
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseData_vtable {
    pub Serialize: unsafe fn(*mut BuilderProducedPreparseData, *mut Isolate) -> Handle_PreparseData,
    pub Serialize_2: unsafe fn(*mut BuilderProducedPreparseData, *mut LocalIsolate) -> Handle_PreparseData,
    pub Serialize_3: unsafe fn(*mut BuilderProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderProducedPreparseData {
    pub base: ProducedPreparseData,
    pub builder_: *mut PreparseDataBuilder,
}

pub static BuilderProducedPreparseData_VTABLE: rt::Const<(rt::VTable<BuilderProducedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BuilderProducedPreparseData_vtable {
            Serialize: BuilderProducedPreparseData::Serialize_Isolate_ptr,
            Serialize_2: BuilderProducedPreparseData::Serialize_LocalIsolate_ptr,
            Serialize_3: BuilderProducedPreparseData::Serialize,
        },
    },));

impl BuilderProducedPreparseData {
    #[inline]
    pub unsafe fn new(builder: *mut PreparseDataBuilder) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), builder_: builder };
        this.base.vptr = &raw const BuilderProducedPreparseData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Serialize_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) -> Handle_PreparseData {
        PreparseDataBuilder::Serialize_Isolate_ptr((*this).builder_, isolate)
    }

    #[inline]
    pub unsafe fn Serialize_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_PreparseData {
        PreparseDataBuilder::Serialize_LocalIsolate_ptr((*this).builder_, isolate)
    }

    #[inline]
    pub unsafe fn Serialize(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        PreparseDataBuilder::Serialize((*this).builder_, zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseData_vtable {
    pub Serialize: unsafe fn(*mut OnHeapProducedPreparseData, *mut Isolate) -> Handle_PreparseData,
    pub Serialize_2: unsafe fn(*mut OnHeapProducedPreparseData, *mut LocalIsolate) -> Handle_PreparseData,
    pub Serialize_3: unsafe fn(*mut OnHeapProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnHeapProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data_: Handle_PreparseData,
}

pub static OnHeapProducedPreparseData_VTABLE: rt::Const<(rt::VTable<OnHeapProducedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OnHeapProducedPreparseData_vtable {
            Serialize: OnHeapProducedPreparseData::Serialize_Isolate_ptr,
            Serialize_2: OnHeapProducedPreparseData::Serialize_LocalIsolate_ptr,
            Serialize_3: OnHeapProducedPreparseData::Serialize,
        },
    },));

impl OnHeapProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: Handle_PreparseData) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data_: data };
        this.base.vptr = &raw const OnHeapProducedPreparseData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Serialize_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) -> Handle_PreparseData { (*this).data_ }

    #[inline]
    pub unsafe fn Serialize_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_PreparseData {
        (*this).data_
    }

    #[inline]
    pub unsafe fn Serialize(this: *mut Self, zone: *mut Zone) -> *mut ZonePreparseData {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseData_vtable {
    pub Serialize: unsafe fn(*mut ZoneProducedPreparseData, *mut Isolate) -> Handle_PreparseData,
    pub Serialize_2: unsafe fn(*mut ZoneProducedPreparseData, *mut LocalIsolate) -> Handle_PreparseData,
    pub Serialize_3: unsafe fn(*mut ZoneProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneProducedPreparseData {
    pub base: ProducedPreparseData,
    pub data_: *mut ZonePreparseData,
}

pub static ZoneProducedPreparseData_VTABLE: rt::Const<(rt::VTable<ZoneProducedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneProducedPreparseData_vtable {
            Serialize: ZoneProducedPreparseData::Serialize_Isolate_ptr,
            Serialize_2: ZoneProducedPreparseData::Serialize_LocalIsolate_ptr,
            Serialize_3: ZoneProducedPreparseData::Serialize,
        },
    },));

impl ZoneProducedPreparseData {
    #[inline]
    pub unsafe fn new(data: *mut ZonePreparseData) -> Self {
        let mut this = Self { base: ProducedPreparseData::new(), data_: data };
        this.base.vptr = &raw const ZoneProducedPreparseData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Serialize_Isolate_ptr(this: *mut Self, isolate: *mut Isolate) -> Handle_PreparseData {
        ZonePreparseData::Serialize((*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn Serialize_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_PreparseData {
        ZonePreparseData::Serialize_LocalIsolate_ptr((*this).data_, isolate)
    }

    #[inline]
    pub unsafe fn Serialize(this: *mut Self, mut zone: *mut Zone) -> *mut ZonePreparseData {
        let mut data = Vector_u8::new_u8_ptr(
            ZoneVector_u8::data(ZonePreparseData::byte_data((*this).data_)),
            ZoneVector_u8::size(ZonePreparseData::byte_data((*this).data_)),
        );
        Zone::New_ZonePreparseData_bfd2(
            zone,
            &raw mut zone,
            &mut &raw mut data,
            &mut ZonePreparseData::children_length((*this).data_),
        )
    }
}

impl ProducedPreparseData {
    pub unsafe fn For_PreparseDataBuilder_ptr(mut builder: *mut PreparseDataBuilder, zone: *mut Zone) -> *mut Self {
        Zone::New_f114(zone, &raw mut builder) as *mut Self
    }

    pub unsafe fn For(mut data: Handle_PreparseData, zone: *mut Zone) -> *mut Self {
        Zone::New_1f89(zone, &raw mut data) as *mut Self
    }

    pub unsafe fn For_ZonePreparseData_ptr(mut data: *mut ZonePreparseData, zone: *mut Zone) -> *mut Self {
        Zone::New_da1f(zone, &raw mut data) as *mut Self
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    pub unsafe fn GetDataForSkippableFunction(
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
        let reading_scope = BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope::new(this);
        rt::check!(
            (*(*this).scope_data_.op_arrow())
                .HasRemainingBytes(PreparseByteDataConstants::kSkippableFunctionMinDataSize),
            V8_Fatal,
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let start_position_from_data =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let _cmp = CmpEQImpl_i32_i32(start_position, start_position_from_data);
        rt::check!(_cmp, V8_Fatal, c"start_position == start_position_from_data");
        *end_position =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let _cmp = CmpGTImpl_i32_i32(*end_position, start_position);
        rt::check!(_cmp, V8_Fatal, c"*end_position > start_position");
        let has_data_and_num_parameters =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadVarint32((*this).scope_data_.op_arrow()) as u32;
        let has_data = BitField_bool_0_1::decode(has_data_and_num_parameters);
        *num_parameters = BitField_u16_2_16::decode(has_data_and_num_parameters) as i32;
        let length_equals_parameters = BitField_bool_1_1::decode(has_data_and_num_parameters);
        if length_equals_parameters {
            *function_length = *num_parameters;
        } else {
            *function_length =
                BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        }
        *num_inner_functions =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let language_and_super =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadQuarter((*this).scope_data_.op_arrow());
        *language_mode = BitField_LanguageMode_0_1_u8::decode(language_and_super);
        *uses_super_property = BitField_bool_1_1_u8::decode(language_and_super);
        if !has_data {
            return std::ptr::null_mut::<ProducedPreparseData>();
        }
        // Retrieve the corresponding PreparseData and associate it to the
        // skipped function. If the skipped functions contains inner functions, those
        // can be skipped when the skipped function is eagerly parsed.
        OnHeapConsumedPreparseData::GetChildData(this as *mut OnHeapConsumedPreparseData, zone, {
            let v_1 = (*this).child_index_;
            (*this).child_index_ = v_1.wrapping_add(1);
            v_1
        })
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    pub unsafe fn GetDataForSkippableFunction(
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
        let reading_scope = BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope::new(this);
        rt::check!(
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::HasRemainingBytes(
                (*this).scope_data_.op_arrow(),
                PreparseByteDataConstants::kSkippableFunctionMinDataSize
            ),
            V8_Fatal,
            c"scope_data_->HasRemainingBytes( PreparseByteDataConstants::kSkippableFunctionMinDataSize)"
        );
        let start_position_from_data =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let _cmp = CmpEQImpl_i32_i32(start_position, start_position_from_data);
        rt::check!(_cmp, V8_Fatal, c"start_position == start_position_from_data");
        *end_position =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let _cmp = CmpGTImpl_i32_i32(*end_position, start_position);
        rt::check!(_cmp, V8_Fatal, c"*end_position > start_position");
        let has_data_and_num_parameters =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadVarint32((*this).scope_data_.op_arrow()) as u32;
        let has_data = BitField_bool_0_1::decode(has_data_and_num_parameters);
        *num_parameters = BitField_u16_2_16::decode(has_data_and_num_parameters) as i32;
        let length_equals_parameters = BitField_bool_1_1::decode(has_data_and_num_parameters);
        if length_equals_parameters {
            *function_length = *num_parameters;
        } else {
            *function_length =
                BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        }
        *num_inner_functions =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadVarint32((*this).scope_data_.op_arrow());
        let language_and_super =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadQuarter((*this).scope_data_.op_arrow());
        *language_mode = BitField_LanguageMode_0_1_u8::decode(language_and_super);
        *uses_super_property = BitField_bool_1_1_u8::decode(language_and_super);
        if !has_data {
            return std::ptr::null_mut::<ProducedPreparseData>();
        }
        // Retrieve the corresponding PreparseData and associate it to the
        // skipped function. If the skipped functions contains inner functions, those
        // can be skipped when the skipped function is eagerly parsed.
        ZoneConsumedPreparseData::GetChildData(this as *mut ZoneConsumedPreparseData, zone, {
            let v_1 = (*this).child_index_;
            (*this).child_index_ = v_1.wrapping_add(1);
            v_1
        })
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    pub unsafe fn RestoreScopeAllocationData(
        this: *mut Self,
        scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        let reading_scope = BaseConsumedPreparseData_Tagged_PreparseData_ByteData_ReadingScope::new(this);
        Self::RestoreDataForScope(this, scope as *mut Scope, ast_value_factory, zone);
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    pub unsafe fn RestoreScopeAllocationData(
        this: *mut Self,
        scope: *mut DeclarationScope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        let reading_scope = BaseConsumedPreparseData_ZoneVectorWrapper_ByteData_ReadingScope::new(this);
        Self::RestoreDataForScope(this, scope as *mut Scope, ast_value_factory, zone);
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    pub unsafe fn RestoreDataForScope(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        if Scope::is_declaration_scope(scope) && DeclarationScope::is_skipped_function(Scope::AsDeclarationScope(scope))
        {
            return;
        }
        // It's possible that scope is not present in the data at all (since PreParser
        // doesn't create the corresponding scope). In this case, the Scope won't
        // contain any variables for which we need the data.
        if !PreparseDataBuilder::ScopeNeedsData(scope) {
            return;
        }
        rt::check!(
            (*(*this).scope_data_.op_arrow()).HasRemainingBytes(PreparseByteDataConstants::kUint8Size),
            V8_Fatal,
            c"scope_data_->HasRemainingBytes(ByteData::kUint8Size)"
        );
        let scope_data_flags =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadUint8((*this).scope_data_.op_arrow()) as u32;
        if BitField_bool_0_1_u8::decode(scope_data_flags as u8) {
            Scope::RecordEvalCall(scope);
        }
        if BitField_bool_1_1_u8::decode(scope_data_flags as u8) {
            Scope::RecordInnerScopeEvalCall(scope);
        }
        if BitField_bool_2_1_u8::decode(scope_data_flags as u8) {
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Scope::AsDeclarationScope(scope));
        }
        if BitField_bool_3_1_u8::decode(scope_data_flags as u8) {
            let mut var = ClassScope::class_variable(Scope::AsClassScope(scope));
            // An anonymous class whose class variable needs to be saved might not
            // have the class variable created during reparse since we skip parsing
            // the inner scopes that contain potential access to static private
            // methods. So create it now.
            if var.is_null() {
                var = ClassScope::DeclareClassVariable(
                    Scope::AsClassScope(scope),
                    ast_value_factory,
                    AstValueFactory::empty_string(ast_value_factory),
                    kNoSourcePosition,
                );
                let mut factory = AstNodeFactory::new(ast_value_factory, zone);
                let declaration =
                    AstNodeFactory::NewVariableDeclaration(&raw mut factory, kNoSourcePosition) as *mut Declaration;
                ThreadedListBase_Declaration_EmptyBase::Add(Scope::declarations(scope), declaration);
                Declaration::set_var(declaration, var);
            }
            Variable::set_is_used(var);
            Variable::ForceContextAllocation(var);
            Variable::set_maybe_assigned(var);
            ClassScope::set_should_save_class_variable(Scope::AsClassScope(scope));
        }
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
            if !function.is_null() {
                Self::RestoreDataForVariable(this, function);
            }
        }
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let mut var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if IsSerializableVariableMode(Variable::mode(var)) {
                Self::RestoreDataForVariable(this, var);
            }
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        Self::RestoreDataForInnerScopes(this, scope, ast_value_factory, zone);
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    pub unsafe fn RestoreDataForScope(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        if Scope::is_declaration_scope(scope) && DeclarationScope::is_skipped_function(Scope::AsDeclarationScope(scope))
        {
            return;
        }
        // It's possible that scope is not present in the data at all (since PreParser
        // doesn't create the corresponding scope). In this case, the Scope won't
        // contain any variables for which we need the data.
        if !PreparseDataBuilder::ScopeNeedsData(scope) {
            return;
        }
        rt::check!(
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::HasRemainingBytes(
                (*this).scope_data_.op_arrow(),
                PreparseByteDataConstants::kUint8Size
            ),
            V8_Fatal,
            c"scope_data_->HasRemainingBytes(ByteData::kUint8Size)"
        );
        let scope_data_flags =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadUint8((*this).scope_data_.op_arrow()) as u32;
        if BitField_bool_0_1_u8::decode(scope_data_flags as u8) {
            Scope::RecordEvalCall(scope);
        }
        if BitField_bool_1_1_u8::decode(scope_data_flags as u8) {
            Scope::RecordInnerScopeEvalCall(scope);
        }
        if BitField_bool_2_1_u8::decode(scope_data_flags as u8) {
            DeclarationScope::RecordNeedsPrivateNameContextChainRecalc(Scope::AsDeclarationScope(scope));
        }
        if BitField_bool_3_1_u8::decode(scope_data_flags as u8) {
            let mut var = ClassScope::class_variable(Scope::AsClassScope(scope));
            // An anonymous class whose class variable needs to be saved might not
            // have the class variable created during reparse since we skip parsing
            // the inner scopes that contain potential access to static private
            // methods. So create it now.
            if var.is_null() {
                var = ClassScope::DeclareClassVariable(
                    Scope::AsClassScope(scope),
                    ast_value_factory,
                    AstValueFactory::empty_string(ast_value_factory),
                    kNoSourcePosition,
                );
                let mut factory = AstNodeFactory::new(ast_value_factory, zone);
                let declaration =
                    AstNodeFactory::NewVariableDeclaration(&raw mut factory, kNoSourcePosition) as *mut Declaration;
                ThreadedListBase_Declaration_EmptyBase::Add(Scope::declarations(scope), declaration);
                Declaration::set_var(declaration, var);
            }
            Variable::set_is_used(var);
            Variable::ForceContextAllocation(var);
            Variable::set_maybe_assigned(var);
            ClassScope::set_should_save_class_variable(Scope::AsClassScope(scope));
        }
        if Scope::is_function_scope(scope) {
            let function = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
            if !function.is_null() {
                Self::RestoreDataForVariable(this, function);
            }
        }
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let mut var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            if IsSerializableVariableMode(Variable::mode(var)) {
                Self::RestoreDataForVariable(this, var);
            }
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        Self::RestoreDataForInnerScopes(this, scope, ast_value_factory, zone);
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    pub unsafe fn RestoreDataForVariable(this: *mut Self, var: *mut Variable) {
        let variable_data =
            BaseConsumedPreparseData_Tagged_PreparseData_ByteData::ReadQuarter((*this).scope_data_.op_arrow());
        if BitField_bool_0_1_u8::decode(variable_data) {
            Variable::SetMaybeAssigned(var);
        }
        if BitField_bool_1_1_u8::decode(variable_data) {
            Variable::set_is_used(var);
            Variable::ForceContextAllocation(var);
        }
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    pub unsafe fn RestoreDataForVariable(this: *mut Self, var: *mut Variable) {
        let variable_data =
            BaseConsumedPreparseData_ZoneVectorWrapper_ByteData::ReadQuarter((*this).scope_data_.op_arrow());
        if BitField_bool_0_1_u8::decode(variable_data) {
            Variable::SetMaybeAssigned(var);
        }
        if BitField_bool_1_1_u8::decode(variable_data) {
            Variable::set_is_used(var);
            Variable::ForceContextAllocation(var);
        }
    }
}

impl BaseConsumedPreparseData_Tagged_PreparseData {
    pub unsafe fn RestoreDataForInnerScopes(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            Self::RestoreDataForScope(this, inner, ast_value_factory, zone);
            inner = Scope::sibling(inner);
        }
    }
}

impl BaseConsumedPreparseData_ZoneVectorWrapper {
    pub unsafe fn RestoreDataForInnerScopes(
        this: *mut Self,
        scope: *mut Scope,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        let mut inner = Scope::inner_scope(scope);
        while !inner.is_null() {
            Self::RestoreDataForScope(this, inner, ast_value_factory, zone);
            inner = Scope::sibling(inner);
        }
    }
}

impl OnHeapConsumedPreparseData {
    pub unsafe fn GetScopeData(this: *mut Self) -> Tagged_PreparseData { (*this).data_.op_deref() }

    pub unsafe fn GetChildData(this: *mut Self, zone: *mut Zone, index: i32) -> *mut ProducedPreparseData {
        let child_data_handle = Handle_PreparseData::new_LocalIsolate_ptr(
            PreparseData::get_child((*this).data_.op_arrow().op_arrow(), index),
            (*this).isolate_,
        );
        ProducedPreparseData::For(child_data_handle, zone)
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut LocalIsolate, data: Handle_PreparseData) {
        *(this as *mut BaseConsumedPreparseData_Tagged_PreparseData) =
            BaseConsumedPreparseData_Tagged_PreparseData::new();
        (*this).base.base.vptr = &raw const OnHeapConsumedPreparseData_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).data_ = data;
    }
}

impl ZonePreparseData {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, byte_data: *mut Vector_u8, children_length: i32) {
        (*this).byte_data_ = ZoneVector_u8::new_u8_ptr_2ea9((*byte_data).begin(), (*byte_data).end(), zone);
        (*this).children_ = ZoneVector_ZonePreparseData_ptr::new(children_length as usize, zone);
    }

    pub unsafe fn Serialize(this: *mut Self, isolate: *mut Isolate) -> Handle_PreparseData {
        let data_size = ZoneVector_u8::size(Self::byte_data(this)) as i32;
        let child_data_length = Self::children_length(this);
        let result = FactoryBase_Factory::NewPreparseData(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            data_size,
            child_data_length,
        );
        PreparseData::copy_in(result.op_arrow().op_arrow(), 0, ZoneVector_u8::data(Self::byte_data(this)), data_size);
        for i in 0..child_data_length {
            let child = Self::get_child(this, i);
            let child_data = DirectHandle_PreparseData::new_PreparseData(Self::Serialize(child, isolate));
            PreparseData::set_child(result.op_arrow().op_arrow(), i, child_data.op_deref(), UPDATE_WRITE_BARRIER);
        }
        result
    }

    pub unsafe fn Serialize_LocalIsolate_ptr(this: *mut Self, isolate: *mut LocalIsolate) -> Handle_PreparseData {
        let data_size = ZoneVector_u8::size(Self::byte_data(this)) as i32;
        let child_data_length = Self::children_length(this);
        let result = FactoryBase_LocalFactory::NewPreparseData(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            data_size,
            child_data_length,
        );
        PreparseData::copy_in(result.op_arrow().op_arrow(), 0, ZoneVector_u8::data(Self::byte_data(this)), data_size);
        for i in 0..child_data_length {
            let child = Self::get_child(this, i);
            let child_data =
                DirectHandle_PreparseData::new_PreparseData(Self::Serialize_LocalIsolate_ptr(child, isolate));
            PreparseData::set_child(result.op_arrow().op_arrow(), i, child_data.op_deref(), UPDATE_WRITE_BARRIER);
        }
        result
    }
}

impl ZoneConsumedPreparseData {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, data: *mut ZonePreparseData) {
        *(this as *mut BaseConsumedPreparseData_ZoneVectorWrapper) = BaseConsumedPreparseData_ZoneVectorWrapper::new();
        (*this).base.base.vptr = &raw const ZoneConsumedPreparseData_VTABLE.0.0.slots as *const rt::Table;
        (*this).data_ = data;
        (*this).scope_data_wrapper_ =
            ZoneVectorWrapper::new_ZoneVector_u8_ptr(ZonePreparseData::byte_data((*this).data_));
    }

    pub unsafe fn GetScopeData(this: *mut Self) -> ZoneVectorWrapper { (*this).scope_data_wrapper_ }

    pub unsafe fn GetChildData(this: *mut Self, zone: *mut Zone, child_index: i32) -> *mut ProducedPreparseData {
        let _cmp = CmpGTImpl_i32_i32(ZonePreparseData::children_length((*this).data_), child_index);
        rt::check!(_cmp, V8_Fatal, c"data_->children_length() > child_index");
        let child_data = ZonePreparseData::get_child((*this).data_, child_index);
        if child_data.is_null() {
            return std::ptr::null_mut::<ProducedPreparseData>();
        }
        ProducedPreparseData::For_ZonePreparseData_ptr(child_data, zone)
    }
}

impl ConsumedPreparseData {
    pub unsafe fn For_Isolate_ptr(isolate: *mut Isolate, data: Handle_PreparseData) -> unique_ptr_ConsumedPreparseData {
        Self::For_LocalIsolate_ptr(Isolate::main_thread_local_isolate(isolate), data)
    }

    pub unsafe fn For_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        data: Handle_PreparseData,
    ) -> unique_ptr_ConsumedPreparseData {
        unique_ptr_ConsumedPreparseData::new_8920(&mut rt::scoped(make_unique_4f4a(isolate, data)).0)
    }

    pub unsafe fn For(zone: *mut Zone, data: *mut ZonePreparseData) -> unique_ptr_ConsumedPreparseData {
        if data.is_null() {
            return unique_ptr_ConsumedPreparseData::new_55eb();
        }
        unique_ptr_ConsumedPreparseData::new_9349(&mut rt::scoped(make_unique_31b3(zone, data)).0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseByteDataConstants {
    pub _empty: u8,
}

impl PreparseByteDataConstants {
    pub const kVarint32MinSize: usize = 1;

    pub const kVarint32MaxSize: usize = 5;

    pub const kUint8Size: usize = 1;

    pub const kSkippableFunctionMinDataSize: usize = 4 * Self::kVarint32MinSize + 1 * Self::kUint8Size;

    // A skippable function writes up to 5 Varint32s (start_position,
    // end_position, has_data_and_num_parameters, function_length when
    // length != num_parameters, and num_inner_functions) plus 1 Quarter
    // (language_and_super).
    pub const kSkippableFunctionMaxDataSize: usize = 5 * Self::kVarint32MaxSize + 1 * Self::kUint8Size;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBuilder {
    pub parent_: *mut PreparseDataBuilder,
    pub byte_data_: PreparseDataBuilder_ByteData,
    pub children_buffer_: ScopedList_PreparseDataBuilder_ptr_void_ptr,
    pub function_scope_: *mut DeclarationScope,
    pub function_length_: i32,
    pub num_inner_functions_: i32,
    pub num_inner_with_data_: i32,
    pub bits: u8,
}

impl PreparseDataBuilder {
    #[inline(always)]
    pub unsafe fn children_(&self) -> *mut Vector_PreparseDataBuilder_ptr {
        (&raw const *self as *mut u8).add(32) as *mut Vector_PreparseDataBuilder_ptr
    }

    // Whether we've given up producing the data for this function.
    #[inline(always)]
    pub unsafe fn bailed_out_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_bailed_out_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_data_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_data_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

// For gathering the inner function data and splitting it up according to the
// laziness boundaries. Each lazy function gets its own
// ProducedPreparseData, and so do all lazy functions inside it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBuilder_DataGatheringScope {
    pub preparser_: *mut PreParser,
    pub builder_: *mut PreparseDataBuilder,
}

impl rt::Destroy for PreparseDataBuilder_DataGatheringScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreparseDataBuilder_DataGatheringScope) {
        PreparseDataBuilder_DataGatheringScope::dtor(this)
    }
}

impl PreparseDataBuilder_DataGatheringScope {
    #[inline]
    pub unsafe fn new(preparser: *mut PreParser) -> Self {
        Self { preparser_: preparser, builder_: std::ptr::null_mut::<PreparseDataBuilder>() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).builder_.is_null() {
            return;
        }
        Self::Close(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBuilder_ByteData {
    // Once the data is finalized, it lives in a Zone, this implies
    // is_finalized_ == true.
    pub zone_byte_data_: Vector_u8,
    pub free_quarters_in_last_byte_: u8,
}

impl PreparseDataBuilder_ByteData {
    // Only used during construction (is_finalized_ == false).
    #[inline(always)]
    pub unsafe fn byte_data_(&self) -> *mut *mut vector_u8 { &raw const *self as *mut *mut vector_u8 }

    #[inline(always)]
    pub unsafe fn index_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(8) as *mut i32 }
}

impl PreparseDataBuilder_ByteData {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { zone_byte_data_: rt::room!(Vector_u8), free_quarters_in_last_byte_: 0 };
        *this.byte_data_() = std::ptr::null_mut::<vector_u8>();
        *this.index_() = 0;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseData_vtable {
    pub Serialize: unsafe fn(*mut ProducedPreparseData, *mut Isolate) -> Handle_PreparseData,
    pub Serialize_2: unsafe fn(*mut ProducedPreparseData, *mut LocalIsolate) -> Handle_PreparseData,
    pub Serialize_3: unsafe fn(*mut ProducedPreparseData, *mut Zone) -> *mut ZonePreparseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducedPreparseData {
    pub vptr: *const rt::Table,
}

pub static ProducedPreparseData_VTABLE: rt::Const<(rt::VTable<ProducedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProducedPreparseData_vtable {
            Serialize: |p0, p1| rt::pure_virtual(),
            Serialize_2: |p0, p1| rt::pure_virtual(),
            Serialize_3: |p0, p1| rt::pure_virtual(),
        },
    },));

impl ProducedPreparseData {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ProducedPreparseData_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumedPreparseData_vtable {
    pub destroy: unsafe fn(*mut ConsumedPreparseData),
    pub delete: unsafe fn(*mut ConsumedPreparseData),
    pub GetDataForSkippableFunction: unsafe fn(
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
    pub RestoreScopeAllocationData:
        unsafe fn(*mut ConsumedPreparseData, *mut DeclarationScope, *mut AstValueFactory, *mut Zone),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumedPreparseData {
    pub vptr: *const rt::Table,
}

pub static ConsumedPreparseData_VTABLE: rt::Const<(rt::VTable<ConsumedPreparseData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConsumedPreparseData_vtable {
            destroy: ConsumedPreparseData::dtor,
            delete: |p0| unsafe {
                ConsumedPreparseData::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetDataForSkippableFunction: |p0, p1, p2, p3, p4, p5, p6, p7, p8| rt::pure_virtual(),
            RestoreScopeAllocationData: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl ConsumedPreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ConsumedPreparseData_VTABLE.0.0.slots as *const rt::Table } }
}

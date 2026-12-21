// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/server-data.cc, src/torque/server-data.h

use crate::lib::map::{MapDeclarable, MapIteratorSourcePositionPair, MapSourcePositionPair, eq};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::vector::vector;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::torque::copies::lib::memory::{make_unique_global_context, make_unique_type_oracle};
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA;
use crate::src::torque::declarable::Declarable;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;
use rt::{Place as _, Ptr, Text as _};

/// This contextual class holds all the necessary data to answer incoming
/// LSP requests. It is reset for each compilation step and all information
/// is calculated eagerly during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerData {
    pub definitions_map: MapSourcePositionPair,
    pub symbols_map: MapDeclarable,
    pub global_context: unique_ptr<GlobalContext, default_delete<GlobalContext>>,
    pub type_oracle: unique_ptr<TypeOracle, default_delete<TypeOracle>>,
}

impl LanguageServerData {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.definitions_map.construct_move(other.definitions_map.p());
        self.symbols_map.construct_move(other.symbols_map.p());
        self.m().global_context = unique_ptr::new_move(other.global_context.p());
        self.m().type_oracle = unique_ptr::new_move(other.type_oracle.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.definitions_map.assign_move::<()>(other.definitions_map.p());
        self.symbols_map.assign_move::<()>(other.symbols_map.p());
        self.global_context.assign_move::<(), (), ()>(other.global_context.p());
        self.type_oracle.assign_move::<(), (), ()>(other.type_oracle.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_oracle.destroy::<(), (), (), ()>();
        self.global_context.destroy::<(), (), (), ()>();
        self.symbols_map.destroy_2();
        self.definitions_map.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.definitions_map.construct();
        self.symbols_map.construct();
        self.m().global_context = unique_ptr::<GlobalContext, default_delete<GlobalContext>>::new();
        self.m().type_oracle = unique_ptr::<TypeOracle, default_delete<TypeOracle>>::new();
    }

    #[inline]
    pub unsafe fn set_global_context(global_context: Ptr<GlobalContext>) {
        {
            rt::temp!(t, unique_ptr<GlobalContext, default_delete<GlobalContext>>);
            *t.p().m() = make_unique_global_context(global_context);
            let a = t.live();
            ContextualVariable::<Self, Self>::get().global_context.assign_move::<(), (), ()>(a);
        }
        ContextualVariable::<Self, Self>::get().prepare_all_declarable_symbols();
    }

    #[inline]
    pub unsafe fn set_type_oracle(type_oracle: Ptr<TypeOracle>) {
        {
            rt::temp!(t, unique_ptr<TypeOracle, default_delete<TypeOracle>>);
            *t.p().m() = make_unique_type_oracle(type_oracle);
            let a = t.live();
            ContextualVariable::<Self, Self>::get().type_oracle.assign_move::<(), (), ()>(a);
        }
    }

    #[inline]
    pub unsafe fn symbols_for_source_id(id: SourceId) -> Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>> {
        ContextualVariable::<Self, Self>::get().symbols_map.index_copy_4(id.p())
    }
}

impl rt::Destroy for LanguageServerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LanguageServerData) { LanguageServerData::destroy(&*this) }
}

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> Ptr<Ptr<ContextualVariableScope<LanguageServerData, LanguageServerData>>> {
        CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA.p()
    }
}

impl LanguageServerData {
    pub unsafe fn add_definition(mut token: SourcePosition, mut definition: SourcePosition) {
        ContextualVariable::<Self, Self>::get()
            .definitions_map
            .index_copy_4(token.source.p())
            .emplace_back_source_position(token.p(), definition.p());
    }

    pub unsafe fn find_definition(source: SourceId, pos: LineAndColumn) -> optional_3<SourcePosition> {
        if !source.is_valid() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let iter: MapIteratorSourcePositionPair =
            ContextualVariable::<Self, Self>::get().definitions_map.find_mut(source.p());
        if eq(iter, ContextualVariable::<Self, Self>::get().definitions_map.end_mut()) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let range = iter.arrow().second.p();
        for mapping in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            let current = mapping.first;
            if current.contains(pos) {
                return optional_3::from_value_4(mapping.second.p());
            }
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    /// Splits all declarables up by SourceId and filters out auto-generated ones.
    pub unsafe fn prepare_all_declarable_symbols(&self) {
        let all_declarables = self.global_context.arrow().declarables.p();
        for declarable in rt::each(all_declarables.begin().__i, all_declarables.end().__i) {
            // Class field accessors and implicit specializations are
            // auto-generated and should not show up.
            if !declarable.arrow().is_user_defined() {
                continue;
            }
            let source = declarable.arrow().position().source;
            self.symbols_map.index_copy_4(source.p()).push_back_move_4(declarable.get());
        }
    }
}

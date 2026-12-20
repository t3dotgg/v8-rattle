// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/server-data.cc, src/torque/server-data.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::map::{MapDeclarable, MapSourcePositionPairVector, __map_iterator, eq};
use crate::lib::memory::{UniquePtrGlobalContext, UniquePtrTypeOracle, make_unique_with_args_3};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::tree::{TreeIteratorSourcePositionPairVector, TreeNodeSourcePosition};
use crate::lib::vector::{
    VectorDeclarablePtrAllocator, VectorDeclarableUniquePtrAllocator, VectorSourcePositionPairAllocator,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::torque::ast::Construct;
use crate::src::torque::copies::src::base::contextual::CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA;
use crate::src::torque::declarable::Declarable;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;

/// This contextual class holds all the necessary data to answer incoming
/// LSP requests. It is reset for each compilation step and all information
/// is calculated eagerly during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerData {
    pub definitions_map: MapSourcePositionPairVector,
    pub symbols_map: MapDeclarable,
    pub global_context: UniquePtrGlobalContext,
    pub type_oracle: UniquePtrTypeOracle,
}

impl LanguageServerData {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        MapSourcePositionPairVector::construct_move(&raw mut (*this).definitions_map, &raw mut (*p1).definitions_map);
        MapDeclarable::construct_move(&raw mut (*this).symbols_map, &raw mut (*p1).symbols_map);
        (*this).global_context = UniquePtrGlobalContext::new_move(&raw mut (*p1).global_context);
        (*this).type_oracle = UniquePtrTypeOracle::new_move(&raw mut (*p1).type_oracle);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MapSourcePositionPairVector::assign_move(&raw mut (*this).definitions_map, &raw mut (*p1).definitions_map);
        MapDeclarable::assign_move(&raw mut (*this).symbols_map, &raw mut (*p1).symbols_map);
        UniquePtrGlobalContext::assign_move_unique_ptr_move(
            &raw mut (*this).global_context,
            &raw mut (*p1).global_context,
        );
        UniquePtrTypeOracle::assign_move_unique_ptr_move(&raw mut (*this).type_oracle, &raw mut (*p1).type_oracle);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTypeOracle::destroy_2::<()>(&raw mut (*this).type_oracle);
        UniquePtrGlobalContext::destroy_2::<()>(&raw mut (*this).global_context);
        MapDeclarable::destroy_12(&raw mut (*this).symbols_map);
        MapSourcePositionPairVector::destroy_12(&raw mut (*this).definitions_map);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for LanguageServerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LanguageServerData::destroy(this) }
}

impl LanguageServerData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapSourcePositionPairVector::construct(&raw mut (*this).definitions_map);
        MapDeclarable::construct(&raw mut (*this).symbols_map);
        (*this).global_context = UniquePtrGlobalContext::new();
        (*this).type_oracle = UniquePtrTypeOracle::new();
    }

    #[inline]
    pub unsafe fn set_global_context(global_context: *mut GlobalContext) {
        {
            rt::temp!(t, UniquePtrGlobalContext);
            *t.p() = make_unique_with_args_3::<*mut GlobalContext, GlobalContext>(global_context);
            let a = t.live();
            UniquePtrGlobalContext::assign_move_unique_ptr_move(
                &raw mut (*ContextualVariable::<Self, Self>::get()).global_context,
                a,
            );
        }
        Self::prepare_all_declarable_symbols(ContextualVariable::<Self, Self>::get());
    }

    #[inline]
    pub unsafe fn set_type_oracle(type_oracle: *mut TypeOracle) {
        {
            rt::temp!(t, UniquePtrTypeOracle);
            *t.p() = make_unique_with_args_3::<*mut TypeOracle, TypeOracle>(type_oracle);
            let a = t.live();
            UniquePtrTypeOracle::assign_move_unique_ptr_move(
                &raw mut (*ContextualVariable::<Self, Self>::get()).type_oracle,
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn symbols_for_source_id(id: SourceId) -> *const VectorDeclarablePtrAllocator {
        MapDeclarable::index_2(&raw mut (*ContextualVariable::<Self, Self>::get()).symbols_map, &raw const id)
    }
}

impl rt::Destroy for LanguageServerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LanguageServerData) { LanguageServerData::destroy(this) }
}

impl Construct for LanguageServerData {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LanguageServerData::construct(this) }
}

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScope<LanguageServerData, LanguageServerData> {
        CONTEXTUAL_VARIABLE_TOP_LANGUAGE_SERVER_DATA.p()
    }
}

impl LanguageServerData {
    pub unsafe fn add_definition(mut token: SourcePosition, mut definition: SourcePosition) {
        VectorSourcePositionPairAllocator::emplace_back_source_position_ref(
            MapSourcePositionPairVector::index_2(
                &raw mut (*ContextualVariable::<Self, Self>::get()).definitions_map,
                &raw const token.source,
            ),
            &raw mut token,
            &raw mut definition,
        );
    }

    pub unsafe fn find_definition(source: SourceId, pos: LineAndColumn) -> optional<SourcePosition> {
        if !source.is_valid() {
            return optional::from_nullopt_t(NULLOPT);
        }
        let iter: __map_iterator<TreeIteratorSourcePositionPairVector> = MapSourcePositionPairVector::find(
            &raw mut (*ContextualVariable::<Self, Self>::get()).definitions_map,
            &raw const source,
        );
        if eq::<SourceId, VectorSourcePositionPairAllocator, TreeNodeSourcePosition>(
            iter,
            MapSourcePositionPairVector::end(&raw mut (*ContextualVariable::<Self, Self>::get()).definitions_map),
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let range = &raw mut (*__map_iterator::<TreeIteratorSourcePositionPairVector>::arrow(&raw const iter)).second;
        for mapping in rt::each(
            VectorSourcePositionPairAllocator::begin(range).__i,
            VectorSourcePositionPairAllocator::end(range).__i,
        ) {
            let current = (*mapping).first;
            if SourcePosition::contains(&raw const current, pos) {
                return optional::from_v_3(&raw const (*mapping).second);
            }
        }
        optional::from_nullopt_t(NULLOPT)
    }

    /// Splits all declarables up by SourceId and filters out auto-generated ones.
    pub unsafe fn prepare_all_declarable_symbols(this: *mut Self) {
        let all_declarables = &raw const (*(*this).global_context.arrow()).declarables;
        for declarable in rt::each(
            VectorDeclarableUniquePtrAllocator::begin_const(all_declarables).__i,
            VectorDeclarableUniquePtrAllocator::end_const(all_declarables).__i,
        ) {
            // Class field accessors and implicit specializations are
            // auto-generated and should not show up.
            if !Declarable::is_user_defined((*declarable).arrow()) {
                continue;
            }
            let source = Declarable::position((*declarable).arrow()).source;
            VectorDeclarablePtrAllocator::push_back_move_move_5(
                MapDeclarable::index_2(&raw mut (*this).symbols_map, &raw const source),
                (*declarable).get(),
            );
        }
    }
}

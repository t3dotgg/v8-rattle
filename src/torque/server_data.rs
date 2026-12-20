// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/server-data.cc, src/torque/server-data.h

use crate::include::v8_maybe::Destroy;
use crate::lib::map::{MapDeclarable, MapIteratorSourcePositionPair, MapSourcePositionPair, eq};
use crate::lib::memory::{allocator, default_delete, make_unique_with_args_3, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::tree::TreeNodeSourcePositionPair;
use crate::lib::vector::{VectorDeclarable, VectorSourcePosition, vector};
use crate::src::base::contextual::{Construct, ContextualVariable, ContextualVariableScope};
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
    pub definitions_map: MapSourcePositionPair,
    pub symbols_map: MapDeclarable,
    pub global_context: unique_ptr<GlobalContext, default_delete<GlobalContext>>,
    pub type_oracle: unique_ptr<TypeOracle, default_delete<TypeOracle>>,
}

impl LanguageServerData {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        MapSourcePositionPair::construct_move(&raw mut (*this).definitions_map, &raw mut (*other).definitions_map);
        MapDeclarable::construct_move(&raw mut (*this).symbols_map, &raw mut (*other).symbols_map);
        (*this).global_context =
            unique_ptr::<GlobalContext, default_delete<GlobalContext>>::new_move(&raw mut (*other).global_context);
        (*this).type_oracle =
            unique_ptr::<TypeOracle, default_delete<TypeOracle>>::new_move(&raw mut (*other).type_oracle);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MapSourcePositionPair::assign_move(&raw mut (*this).definitions_map, &raw mut (*other).definitions_map);
        MapDeclarable::assign_move(&raw mut (*this).symbols_map, &raw mut (*other).symbols_map);
        unique_ptr::<GlobalContext, default_delete<GlobalContext>>::assign_move_unique_ptr(
            &raw mut (*this).global_context,
            &raw mut (*other).global_context,
        );
        unique_ptr::<TypeOracle, default_delete<TypeOracle>>::assign_move_unique_ptr(
            &raw mut (*this).type_oracle,
            &raw mut (*other).type_oracle,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<TypeOracle, default_delete<TypeOracle>>::destroy_2::<()>(&raw mut (*this).type_oracle);
        unique_ptr::<GlobalContext, default_delete<GlobalContext>>::destroy_2::<()>(&raw mut (*this).global_context);
        MapDeclarable::destroy_4(&raw mut (*this).symbols_map);
        MapSourcePositionPair::destroy_4(&raw mut (*this).definitions_map);
    }
}

rt::forward!(LanguageServerData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl LanguageServerData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapSourcePositionPair::construct(&raw mut (*this).definitions_map);
        MapDeclarable::construct(&raw mut (*this).symbols_map);
        (*this).global_context = unique_ptr::<GlobalContext, default_delete<GlobalContext>>::new();
        (*this).type_oracle = unique_ptr::<TypeOracle, default_delete<TypeOracle>>::new();
    }

    #[inline]
    pub unsafe fn set_global_context(global_context: *mut GlobalContext) {
        {
            rt::temp!(t, unique_ptr<GlobalContext, default_delete<GlobalContext>>);
            *t.p() = make_unique_with_args_3::<*mut GlobalContext, GlobalContext>(global_context);
            let a = t.live();
            unique_ptr::<GlobalContext, default_delete<GlobalContext>>::assign_move_unique_ptr(
                &raw mut (*ContextualVariable::<Self, Self>::get()).global_context,
                a,
            );
        }
        Self::prepare_all_declarable_symbols(ContextualVariable::<Self, Self>::get());
    }

    #[inline]
    pub unsafe fn set_type_oracle(type_oracle: *mut TypeOracle) {
        {
            rt::temp!(t, unique_ptr<TypeOracle, default_delete<TypeOracle>>);
            *t.p() = make_unique_with_args_3::<*mut TypeOracle, TypeOracle>(type_oracle);
            let a = t.live();
            unique_ptr::<TypeOracle, default_delete<TypeOracle>>::assign_move_unique_ptr(
                &raw mut (*ContextualVariable::<Self, Self>::get()).type_oracle,
                a,
            );
        }
    }

    #[inline]
    pub unsafe fn symbols_for_source_id(id: SourceId) -> *const vector<*mut Declarable, allocator<*mut Declarable>> {
        MapDeclarable::index_copy_3(&raw mut (*ContextualVariable::<Self, Self>::get()).symbols_map, &raw const id)
    }
}

impl rt::Destroy for LanguageServerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LanguageServerData) { LanguageServerData::destroy(this) }
}

rt::forward!(LanguageServerData as Construct: construct(this: *mut Self) = Self::construct);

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
        VectorSourcePosition::emplace_back_source_position_ref(
            MapSourcePositionPair::index_copy_3(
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
        let iter: MapIteratorSourcePositionPair = MapSourcePositionPair::find_mut_7(
            &raw mut (*ContextualVariable::<Self, Self>::get()).definitions_map,
            &raw const source,
        );
        if eq::<SourceId, VectorSourcePosition, TreeNodeSourcePositionPair>(
            iter,
            MapSourcePositionPair::end_mut(&raw mut (*ContextualVariable::<Self, Self>::get()).definitions_map),
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let range = &raw mut (*MapIteratorSourcePositionPair::arrow(&raw const iter)).second;
        for mapping in rt::each(VectorSourcePosition::begin_mut(range).__i, VectorSourcePosition::end_mut(range).__i) {
            let current = (*mapping).first;
            if SourcePosition::contains(&raw const current, pos) {
                return optional::from_v_6(&raw const (*mapping).second);
            }
        }
        optional::from_nullopt_t(NULLOPT)
    }

    /// Splits all declarables up by SourceId and filters out auto-generated ones.
    pub unsafe fn prepare_all_declarable_symbols(this: *mut Self) {
        let all_declarables = &raw const (*(*this).global_context.arrow()).declarables;
        for declarable in
            rt::each(VectorDeclarable::begin(all_declarables).__i, VectorDeclarable::end(all_declarables).__i)
        {
            // Class field accessors and implicit specializations are
            // auto-generated and should not show up.
            if !Declarable::is_user_defined((*declarable).arrow()) {
                continue;
            }
            let source = Declarable::position((*declarable).arrow()).source;
            vector::<*mut Declarable, allocator<*mut Declarable>>::push_back_move_7(
                MapDeclarable::index_copy_3(&raw mut (*this).symbols_map, &raw const source),
                (*declarable).get(),
            );
        }
    }
}

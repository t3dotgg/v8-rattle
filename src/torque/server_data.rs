// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/server-data.cc, src/torque/server-data.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_GlobalContext_GlobalContext_0, make_unique_TypeOracle_TypeOracle_0, unique_ptr_GlobalContext,
    unique_ptr_TypeOracle,
};
use crate::src::torque::copies::lib::__optional::optional::optional_SourcePosition;
use crate::src::torque::copies::lib::__vector::vector::{vector_Declarable_ptr, vector_c912, vector_unique_ptr_Declarable};
use crate::src::torque::copies::lib::map::{
    __map_iterator_6413, map_SourceId_918b, map_SourceId_vector_Declarable_ptr, op_eq___map_iterator_6413_ref,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_e067, ContextualVariable_e067_Scope, ContextualVariable_e067_top_,
};
use crate::src::torque::declarable::Declarable;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;

impl ContextualVariable_e067 {
    pub unsafe fn ExportedTop() -> *mut *mut ContextualVariable_e067_Scope { ContextualVariable_e067_top_.p() }
}

impl LanguageServerData {
    pub unsafe fn AddDefinition(mut token: SourcePosition, mut definition: SourcePosition) {
        vector_c912::emplace_back_a89a(
            map_SourceId_918b::op_index(
                &raw mut (*ContextualVariable_e067::Get()).definitions_map_,
                &raw const token.source,
            ),
            &raw mut token,
            &raw mut definition,
        );
    }

    pub unsafe fn FindDefinition(source: SourceId, pos: LineAndColumn) -> optional_SourcePosition {
        if !source.IsValid() {
            return optional_SourcePosition::new_nullopt_t(nullopt);
        }
        let iter =
            map_SourceId_918b::find(&raw mut (*ContextualVariable_e067::Get()).definitions_map_, &raw const source);
        if op_eq___map_iterator_6413_ref(
            iter,
            map_SourceId_918b::end(&raw mut (*ContextualVariable_e067::Get()).definitions_map_),
        ) {
            return optional_SourcePosition::new_nullopt_t(nullopt);
        }
        let range_1: *mut vector_c912 = &raw mut (*__map_iterator_6413::op_arrow(&raw const iter)).second;
        for mapping in rt::each(vector_c912::begin(range_1).__i_, vector_c912::end(range_1).__i_) {
            let current = (*mapping).first;
            if SourcePosition::Contains(&raw const current, pos) {
                return optional_SourcePosition::__Cr_new_SourcePosition_ref_0_SourcePosition_ref_389_111af(
                    &raw const (*mapping).second,
                );
            }
        }
        optional_SourcePosition::new_nullopt_t(nullopt)
    }

    pub unsafe fn PrepareAllDeclarableSymbols(this: *mut Self) {
        let all_declarables: *const vector_unique_ptr_Declarable =
            &raw const (*(*this).global_context_.op_arrow()).declarables_;
        for declarable in rt::each(
            vector_unique_ptr_Declarable::begin(all_declarables).__i_,
            vector_unique_ptr_Declarable::end_const(all_declarables).__i_,
        ) {
            // Class field accessors and implicit specializations are
            // auto-generated and should not show up.
            if !Declarable::IsUserDefined((*declarable).op_arrow()) {
                continue;
            }
            let source = Declarable::Position((*declarable).op_arrow()).source;
            vector_Declarable_ptr::__Cr_push_back_Declarable_ptr_ref_3ca5a(
                map_SourceId_vector_Declarable_ptr::op_index(&raw mut (*this).symbols_map_, &raw const source),
                &mut (*declarable).get(),
            );
        }
    }
}

// This contextual class holds all the necessary data to answer incoming
// LSP requests. It is reset for each compilation step and all information
// is calculated eagerly during compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerData {
    pub definitions_map_: map_SourceId_918b,
    pub symbols_map_: map_SourceId_vector_Declarable_ptr,
    pub global_context_: unique_ptr_GlobalContext,
    pub type_oracle_: unique_ptr_TypeOracle,
}

impl rt::Destroy for LanguageServerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LanguageServerData) { LanguageServerData::dtor(this) }
}

impl LanguageServerData {
    #[inline]
    pub unsafe fn ctor_LanguageServerData_ref(this: *mut Self, p1: *mut Self) {
        map_SourceId_918b::ctor_map_SourceId_918b_ref(
            &raw mut (*this).definitions_map_,
            &raw mut (*p1).definitions_map_,
        );
        map_SourceId_vector_Declarable_ptr::ctor_map_SourceId_vector_Declarable_ptr_ref(
            &raw mut (*this).symbols_map_,
            &raw mut (*p1).symbols_map_,
        );
        (*this).global_context_ = unique_ptr_GlobalContext::new(&raw mut (*p1).global_context_);
        (*this).type_oracle_ = unique_ptr_TypeOracle::new(&raw mut (*p1).type_oracle_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        map_SourceId_918b::op_assign(&raw mut (*this).definitions_map_, &raw mut (*p1).definitions_map_);
        map_SourceId_vector_Declarable_ptr::op_assign(&raw mut (*this).symbols_map_, &raw mut (*p1).symbols_map_);
        unique_ptr_GlobalContext::op_assign(&raw mut (*this).global_context_, &raw mut (*p1).global_context_);
        unique_ptr_TypeOracle::op_assign(&raw mut (*this).type_oracle_, &raw mut (*p1).type_oracle_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_TypeOracle::dtor(&raw mut (*this).type_oracle_);
        unique_ptr_GlobalContext::dtor(&raw mut (*this).global_context_);
        map_SourceId_vector_Declarable_ptr::dtor(&raw mut (*this).symbols_map_);
        map_SourceId_918b::dtor(&raw mut (*this).definitions_map_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_SourceId_918b::ctor(&raw mut (*this).definitions_map_);
        map_SourceId_vector_Declarable_ptr::ctor(&raw mut (*this).symbols_map_);
        (*this).global_context_ = unique_ptr_GlobalContext::new_default_delete_GlobalContext_0();
        (*this).type_oracle_ = unique_ptr_TypeOracle::new_default_delete_TypeOracle_0();
    }

    #[inline]
    pub unsafe fn SetGlobalContext(global_context: *mut GlobalContext) {
        {
            rt::temp!(t_2, unique_ptr_GlobalContext);
            *t_2.p() = make_unique_GlobalContext_GlobalContext_0(global_context);
            let a_1 = t_2.live();
            unique_ptr_GlobalContext::op_assign(&raw mut (*ContextualVariable_e067::Get()).global_context_, a_1);
        }
        Self::PrepareAllDeclarableSymbols(ContextualVariable_e067::Get());
    }

    #[inline]
    pub unsafe fn SetTypeOracle(type_oracle: *mut TypeOracle) {
        {
            rt::temp!(t_2, unique_ptr_TypeOracle);
            *t_2.p() = make_unique_TypeOracle_TypeOracle_0(type_oracle);
            let a_1 = t_2.live();
            unique_ptr_TypeOracle::op_assign(&raw mut (*ContextualVariable_e067::Get()).type_oracle_, a_1);
        }
    }

    #[inline]
    pub unsafe fn SymbolsForSourceId(id: SourceId) -> *const vector_Declarable_ptr {
        map_SourceId_vector_Declarable_ptr::op_index(
            &raw mut (*ContextualVariable_e067::Get()).symbols_map_,
            &raw const id,
        )
    }
}

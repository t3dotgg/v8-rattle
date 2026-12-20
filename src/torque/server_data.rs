// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/server-data.cc, src/torque/server-data.h

use crate::lib::__memory::unique_ptr::{unique_ptr_GlobalContext, unique_ptr_TypeOracle};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__tree_iterator_0c0b, __tree_node_db3d};
use crate::lib::__vector::vector::{vector_Declarable_ptr, vector_c912, vector_unique_ptr_Declarable};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_SourceId_918b, map_SourceId_vector_Declarable_ptr};
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_GlobalContext_GlobalContext_0, make_unique_TypeOracle_TypeOracle_0,
};
use crate::src::torque::copies::src::base::contextual::ContextualVariable_e067_top_;
use crate::src::torque::declarable::Declarable;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::source_positions::{LineAndColumn, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;

impl ContextualVariable<LanguageServerData, LanguageServerData> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `ExportedTop()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn base_ExportedTop_808cd() -> *mut *mut ContextualVariable_Scope<LanguageServerData, LanguageServerData>
    {
        ContextualVariable_e067_top_.p()
    }
}

impl LanguageServerData {
    pub unsafe fn AddDefinition(mut token: SourcePosition, mut definition: SourcePosition) {
        vector_c912::emplace_back_a89a(
            map_SourceId_918b::__Cr_op_index_SourceId_ref_b7193(
                &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).definitions_map_,
                &raw const token.source,
            ),
            &raw mut token,
            &raw mut definition,
        );
    }

    pub unsafe fn FindDefinition(source: SourceId, pos: LineAndColumn) -> __Cr_optional_15d95<SourcePosition> {
        if !source.IsValid() {
            return __Cr_optional_15d95::<SourcePosition>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let iter: __map_iterator<__tree_iterator_0c0b> = map_SourceId_918b::find_SourceId_ref(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).definitions_map_,
            &raw const source,
        );
        if __Cr_op_eq_T_T_414b9::<SourceId, vector_c912, __tree_node_db3d>(
            iter,
            map_SourceId_918b::end::<__tree_node_db3d>(
                &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).definitions_map_,
            ),
        ) {
            return __Cr_optional_15d95::<SourcePosition>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let range_1 =
            &raw mut (*__map_iterator::<__tree_iterator_0c0b>::__Cr_op_arrow_const_f7497(&raw const iter)).second;
        for mapping in rt::each(vector_c912::begin(range_1).__i_, vector_c912::end(range_1).__i_) {
            let current = (*mapping).first;
            if SourcePosition::Contains(&raw const current, pos) {
                return __Cr_optional_15d95::<SourcePosition>::__Cr_new_T_389_bd653(&raw const (*mapping).second);
            }
        }
        __Cr_optional_15d95::<SourcePosition>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }

    /// Splits all declarables up by SourceId and filters out auto-generated ones.
    pub unsafe fn PrepareAllDeclarableSymbols(this: *mut Self) {
        let all_declarables = &raw const (*(*this).global_context_.op_arrow()).declarables_;
        for declarable in rt::each(
            vector_unique_ptr_Declarable::begin_const(all_declarables).__i_,
            vector_unique_ptr_Declarable::end_const(all_declarables).__i_,
        ) {
            // Class field accessors and implicit specializations are
            // auto-generated and should not show up.
            if !Declarable::IsUserDefined((*declarable).op_arrow()) {
                continue;
            }
            let source = Declarable::Position((*declarable).op_arrow()).source;
            vector_Declarable_ptr::__Cr_push_back_T_208ff(
                map_SourceId_vector_Declarable_ptr::__Cr_op_index_SourceId_ref_b7193(
                    &raw mut (*this).symbols_map_,
                    &raw const source,
                ),
                (*declarable).get(),
            );
        }
    }
}

/// This contextual class holds all the necessary data to answer incoming
/// LSP requests. It is reset for each compilation step and all information
/// is calculated eagerly during compilation.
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
        map_SourceId_918b::ctor_T(&raw mut (*this).definitions_map_, &raw mut (*p1).definitions_map_);
        map_SourceId_vector_Declarable_ptr::ctor_T(&raw mut (*this).symbols_map_, &raw mut (*p1).symbols_map_);
        (*this).global_context_ = unique_ptr_GlobalContext::new(&raw mut (*p1).global_context_);
        (*this).type_oracle_ = unique_ptr_TypeOracle::new(&raw mut (*p1).type_oracle_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        map_SourceId_918b::__Cr_op_assign_T_a1aad(&raw mut (*this).definitions_map_, &raw mut (*p1).definitions_map_);
        map_SourceId_vector_Declarable_ptr::__Cr_op_assign_T_a1aad(
            &raw mut (*this).symbols_map_,
            &raw mut (*p1).symbols_map_,
        );
        unique_ptr_GlobalContext::op_assign_unique_ptr_GlobalContext_ref(
            &raw mut (*this).global_context_,
            &raw mut (*p1).global_context_,
        );
        unique_ptr_TypeOracle::op_assign_unique_ptr_TypeOracle_ref(
            &raw mut (*this).type_oracle_,
            &raw mut (*p1).type_oracle_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_TypeOracle::__Cr_dtor_616cd(&raw mut (*this).type_oracle_);
        unique_ptr_GlobalContext::__Cr_dtor_3d15d(&raw mut (*this).global_context_);
        map_SourceId_vector_Declarable_ptr::__Cr_dtor_577a1(&raw mut (*this).symbols_map_);
        map_SourceId_918b::__Cr_dtor_577a1(&raw mut (*this).definitions_map_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_SourceId_918b::ctor(&raw mut (*this).definitions_map_);
        map_SourceId_vector_Declarable_ptr::ctor(&raw mut (*this).symbols_map_);
        (*this).global_context_ = unique_ptr_GlobalContext::new_157();
        (*this).type_oracle_ = unique_ptr_TypeOracle::new_157();
    }

    #[inline]
    pub unsafe fn SetGlobalContext(global_context: *mut GlobalContext) {
        {
            rt::temp!(t_2, unique_ptr_GlobalContext);
            *t_2.p() = make_unique_GlobalContext_GlobalContext_0(global_context);
            let a_1 = t_2.live();
            unique_ptr_GlobalContext::op_assign_unique_ptr_GlobalContext_ref(
                &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).global_context_,
                a_1,
            );
        }
        Self::PrepareAllDeclarableSymbols(ContextualVariable::<Self, Self>::base_Get_189dd());
    }

    #[inline]
    pub unsafe fn SetTypeOracle(type_oracle: *mut TypeOracle) {
        {
            rt::temp!(t_2, unique_ptr_TypeOracle);
            *t_2.p() = make_unique_TypeOracle_TypeOracle_0(type_oracle);
            let a_1 = t_2.live();
            unique_ptr_TypeOracle::op_assign_unique_ptr_TypeOracle_ref(
                &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).type_oracle_,
                a_1,
            );
        }
    }

    #[inline]
    pub unsafe fn SymbolsForSourceId(id: SourceId) -> *const vector_Declarable_ptr {
        map_SourceId_vector_Declarable_ptr::__Cr_op_index_SourceId_ref_b7193(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_189dd()).symbols_map_,
            &raw const id,
        )
    }
}

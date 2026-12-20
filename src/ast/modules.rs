// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/modules.cc, src/ast/modules.h

use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_32cd, __tree_const_iterator_aa6b, __tree_const_iterator_ff28,
    __tree_iterator_d174, __tree_iterator_f7aa, __tree_node_a337, __tree_node_c9a1,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_e2bc};
use crate::lib::map::{
    __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_40e3, map_7e33, map_ea5a,
    map_ff67, multimap_c7b2,
};
use crate::lib::set::set_e53c;
use crate::opaque::__value_type_9c3c;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_String__Undefined, Handle, Handle_Union_String__Undefined, handle_Smi,
    handle_Smi_LocalIsolate_ptr,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_2290, ZoneMap_ccce, ZoneMap_cf99, ZoneMultimap_eec4, ZoneSet_83d4, ZoneVector,
};

impl SourceTextModuleDescriptor_AstRawStringComparer {
    pub unsafe fn call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool {
        AstRawString::Compare(lhs, rhs) < 0
    }
}

impl SourceTextModuleDescriptor_ModuleRequestComparer {
    pub unsafe fn call(
        this: *const Self,
        lhs: *const SourceTextModuleDescriptor_AstModuleRequest,
        rhs: *const SourceTextModuleDescriptor_AstModuleRequest,
    ) -> bool {
        let specifier_comparison = AstRawString::Compare(
            SourceTextModuleDescriptor_AstModuleRequest::specifier(lhs),
            SourceTextModuleDescriptor_AstModuleRequest::specifier(rhs),
        );
        if specifier_comparison != 0 {
            return specifier_comparison < 0;
        }
        let mut lhsIt = map_ff67::cbegin(
            &raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(lhs)).base.base,
        );
        let mut rhsIt = map_ff67::cbegin(
            &raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(rhs)).base.base,
        );
        while __Cr_op_ne_T_T_02a41::<
            *const AstRawString,
            pair<*const AstRawString, Scanner_Location>,
            __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
        >(
            lhsIt,
            map_ff67::cend(&raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(lhs)).base.base),
        ) && __Cr_op_ne_T_T_02a41::<
            *const AstRawString,
            pair<*const AstRawString, Scanner_Location>,
            __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
        >(
            rhsIt,
            map_ff67::cend(&raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(rhs)).base.base),
        ) {
            let assertion_key_comparison = AstRawString::Compare(
                (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const lhsIt))
                    .first,
                (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const rhsIt))
                    .first,
            );
            if assertion_key_comparison != 0 {
                return assertion_key_comparison < 0;
            }
            let assertion_value_comparison = AstRawString::Compare(
                (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const lhsIt))
                    .second
                    .first,
                (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const rhsIt))
                    .second
                    .first,
            );
            if assertion_value_comparison != 0 {
                return assertion_value_comparison < 0;
            }
            __map_const_iterator::<__tree_const_iterator_32cd>::op_inc(&raw mut lhsIt);
            __map_const_iterator::<__tree_const_iterator_32cd>::op_inc(&raw mut rhsIt);
        }
        if map_ff67::size(&raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(lhs)).base.base)
            != map_ff67::size(
                &raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(rhs)).base.base,
            )
        {
            return map_ff67::size(
                &raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(lhs)).base.base,
            ) < map_ff67::size(
                &raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(rhs)).base.base,
            );
        }
        if SourceTextModuleDescriptor_AstModuleRequest::phase(lhs)
            != SourceTextModuleDescriptor_AstModuleRequest::phase(rhs)
        {
            return SourceTextModuleDescriptor_AstModuleRequest::phase(lhs)
                < SourceTextModuleDescriptor_AstModuleRequest::phase(rhs);
        }
        false
    }
}

impl SourceTextModuleDescriptor {
    // The following Add* methods are high-level convenience functions for use by
    // the parser.

    /// import x from "foo.js";
    /// import {x} from "foo.js";
    /// import {x as y} from "foo.js";
    pub unsafe fn AddImport(
        this: *mut Self,
        import_name: *const AstRawString,
        local_name: *const AstRawString,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        loc: Scanner_Location,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) -> bool {
        let entry = Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_Entry>(
            zone,
            SourceTextModuleDescriptor_Entry::new(loc),
        );
        (*entry).local_name = local_name;
        (*entry).import_name = import_name;
        (*entry).module_request =
            Self::AddModuleRequest(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::AddRegularImport(this, entry)
    }

    /// import * as x from "foo.js";
    pub unsafe fn AddStarImport(
        this: *mut Self,
        local_name: *const AstRawString,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        loc: Scanner_Location,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) -> bool {
        let entry = Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_Entry>(
            zone,
            SourceTextModuleDescriptor_Entry::new(loc),
        );
        (*entry).local_name = local_name;
        (*entry).module_request =
            Self::AddModuleRequest(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::AddNamespaceImport(this, entry, zone)
    }

    /// import "foo.js";
    /// import {} from "foo.js";
    /// export {} from "foo.js";  (sic!)
    pub unsafe fn AddEmptyImport(
        this: *mut Self,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        Self::AddModuleRequest(
            this,
            specifier,
            module_import_phase::kEvaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
    }

    /// export {x};
    /// export {x as y};
    /// export VariableStatement
    /// export Declaration
    /// export default ...
    pub unsafe fn AddExport(
        this: *mut Self,
        local_name: *const AstRawString,
        export_name: *const AstRawString,
        loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        let entry = Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_Entry>(
            zone,
            SourceTextModuleDescriptor_Entry::new(loc),
        );
        (*entry).export_name = export_name;
        (*entry).local_name = local_name;
        Self::AddRegularExport(this, entry);
    }

    /// export {x} from "foo.js";
    /// export {x as y} from "foo.js";
    pub unsafe fn AddExport_AstRawString_ptr(
        this: *mut Self,
        import_name: *const AstRawString,
        export_name: *const AstRawString,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        loc: Scanner_Location,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        let entry = Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_Entry>(
            zone,
            SourceTextModuleDescriptor_Entry::new(loc),
        );
        (*entry).export_name = export_name;
        (*entry).import_name = import_name;
        (*entry).module_request = Self::AddModuleRequest(
            this,
            specifier,
            module_import_phase::kEvaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
        Self::AddSpecialExport(this, entry, zone);
    }

    /// export * from "foo.js";
    pub unsafe fn AddStarExport(
        this: *mut Self,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        loc: Scanner_Location,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        let entry = Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_Entry>(
            zone,
            SourceTextModuleDescriptor_Entry::new(loc),
        );
        (*entry).module_request = Self::AddModuleRequest(
            this,
            specifier,
            module_import_phase::kEvaluation,
            import_attributes,
            specifier_loc,
            zone,
        );
        Self::AddSpecialExport(this, entry, zone);
    }
}

pub unsafe fn ToStringOrUndefined_Isolate(
    isolate: *mut Isolate,
    s: *const AstRawString,
) -> Handle_Union_String__Undefined {
    if s.is_null() {
        return Handle_Union_String__Undefined::new_T_172::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    Handle_Union_String__Undefined::new_T_172::<InternalizedString>(AstRawString::string(s))
}

pub unsafe fn ToStringOrUndefined_LocalIsolate(
    isolate: *mut LocalIsolate,
    s: *const AstRawString,
) -> Handle_Union_String__Undefined {
    if s.is_null() {
        return Handle_Union_String__Undefined::new_T_172::<Undefined>(
            FactoryBase::<LocalFactory>::internal_undefined_value_7d506(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
            ),
        );
    }
    Handle_Union_String__Undefined::new_T_172::<InternalizedString>(AstRawString::string(s))
}

impl SourceTextModuleDescriptor_AstModuleRequest {
    pub unsafe fn Serialize_Isolate(this: *const Self, isolate: *mut Isolate) -> DirectHandle<ModuleRequest> {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                map_ff67::size(&raw const (*Self::import_attributes(this)).base.base)
                    .wrapping_mul(ModuleRequest::kAttributeEntrySize) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let raw_import_attributes = import_attributes_array.internal_op_deref_const_6bcd5();
        let mut i: i32 = 0;
        let mut iter = map_ff67::cbegin(&raw const (*Self::import_attributes(this)).base.base);
        while __Cr_op_ne_T_T_02a41::<
            *const AstRawString,
            pair<*const AstRawString, Scanner_Location>,
            __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
        >(iter, map_ff67::cend(&raw const (*Self::import_attributes(this)).base.base))
        {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(
                        (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(
                            &raw const iter,
                        ))
                        .first,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(1) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(
                        (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(
                            &raw const iter,
                        ))
                        .second
                        .first,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(2) as u32,
                Smi::FromInt(
                    (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const iter))
                        .second
                        .second
                        .beg_pos,
                ),
            );
            __map_const_iterator::<__tree_const_iterator_32cd>::op_inc(&raw mut iter);
            i = i.wrapping_add(ModuleRequest::kAttributeEntrySize as i32);
        }
        DirectHandle::<ModuleRequest>::internal_new_T_674_f08ef(ModuleRequest::New_Isolate(
            isolate,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(AstRawString::string(
                Self::specifier(this),
            )),
            (*this).phase_,
            import_attributes_array,
            Self::position(this),
        ))
    }

    pub unsafe fn Serialize_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> DirectHandle<ModuleRequest> {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                map_ff67::size(&raw const (*Self::import_attributes(this)).base.base)
                    .wrapping_mul(ModuleRequest::kAttributeEntrySize) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let raw_import_attributes = import_attributes_array.internal_op_deref_const_6bcd5();
        let mut i: i32 = 0;
        let mut iter = map_ff67::cbegin(&raw const (*Self::import_attributes(this)).base.base);
        while __Cr_op_ne_T_T_02a41::<
            *const AstRawString,
            pair<*const AstRawString, Scanner_Location>,
            __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
        >(iter, map_ff67::cend(&raw const (*Self::import_attributes(this)).base.base))
        {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(
                        (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(
                            &raw const iter,
                        ))
                        .first,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(1) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string(
                        (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(
                            &raw const iter,
                        ))
                        .second
                        .first,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_add(2) as u32,
                Smi::FromInt(
                    (*__map_const_iterator::<__tree_const_iterator_32cd>::__Cr_op_arrow_const_d574b(&raw const iter))
                        .second
                        .second
                        .beg_pos,
                ),
            );
            __map_const_iterator::<__tree_const_iterator_32cd>::op_inc(&raw mut iter);
            i = i.wrapping_add(ModuleRequest::kAttributeEntrySize as i32);
        }
        DirectHandle::<ModuleRequest>::internal_new_T_674_f08ef(ModuleRequest::New_LocalIsolate(
            isolate,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(AstRawString::string(
                Self::specifier(this),
            )),
            (*this).phase_,
            import_attributes_array,
            Self::position(this),
        ))
    }
}

impl SourceTextModuleDescriptor_Entry {
    pub unsafe fn Serialize_Isolate(
        this: *const Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<SourceTextModuleInfoEntry> {
        // TODO(neis): Check earlier?
        rt::check!(Smi::IsValid_i32((*this).module_request), V8_Fatal, c"Smi::IsValid(module_request)");
        DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_674_f08ef(SourceTextModuleInfoEntry::New_Isolate(
            isolate,
            DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_Isolate(
                isolate,
                (*this).export_name,
            )),
            DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_Isolate(
                isolate,
                (*this).local_name,
            )),
            DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_Isolate(
                isolate,
                (*this).import_name,
            )),
            (*this).module_request,
            (*this).cell_index,
            (*this).location.beg_pos,
            (*this).location.end_pos,
        ))
    }

    pub unsafe fn Serialize_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<SourceTextModuleInfoEntry> {
        // TODO(neis): Check earlier?
        rt::check!(Smi::IsValid_i32((*this).module_request), V8_Fatal, c"Smi::IsValid(module_request)");
        DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_674_f08ef(
            SourceTextModuleInfoEntry::New_LocalIsolate(
                isolate,
                DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_LocalIsolate(
                    isolate,
                    (*this).export_name,
                )),
                DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_LocalIsolate(
                    isolate,
                    (*this).local_name,
                )),
                DirectHandle_Union_String__Undefined::internal_new_T_674_f08ef(ToStringOrUndefined_LocalIsolate(
                    isolate,
                    (*this).import_name,
                )),
                (*this).module_request,
                (*this).cell_index,
                (*this).location.beg_pos,
                (*this).location.end_pos,
            ),
        )
    }
}

impl SourceTextModuleDescriptor {
    pub unsafe fn SerializeRegularExports_Isolate(
        this: *const Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
    ) -> DirectHandle<FixedArray> {
        // We serialize regular exports in a way that lets us later iterate over their
        // local names and for each local name immediately access all its export
        // names.  (Regular exports have neither import name nor module request.)

        let mut data = ZoneVector::<Handle<Object>>::internal_new_usize_Zone_ptr_70770(
            (SourceTextModuleInfo::kRegularExportLength as usize)
                .wrapping_mul(multimap_c7b2::__Cr_size_const_9618a(&raw const (*this).regular_exports_.base)),
            zone,
        );
        let mut index: i32 = 0;
        let mut it = multimap_c7b2::__Cr_begin_const_8918a(&raw const (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            it,
            multimap_c7b2::__Cr_end_const_fa16b(&raw const (*this).regular_exports_.base),
        ) {
            // Find out how many export names this local name has.
            let mut next = it;
            let mut count: i32 = 0;
            loop {
                __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut next);
                count = count.wrapping_add(1);
                if !(__Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                    next,
                    multimap_c7b2::__Cr_end_const_fa16b(&raw const (*this).regular_exports_.base),
                ) && (*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(
                    &raw const next,
                ))
                .first
                    == (*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                        .first)
                {
                    break;
                }
            }
            let export_names = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                count as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLocalNameOffset) as usize,
            ) = Handle::<Object>::new_T_172::<InternalizedString>(AstRawString::string(
                (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                    .second)
                    .local_name,
            ));
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportCellIndexOffset) as usize,
            ) = Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                Smi::FromInt(
                    (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                        .second)
                        .cell_index,
                ),
                isolate,
            ));
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportExportNamesOffset) as usize,
            ) = Handle::<Object>::new_T_172::<FixedArray>(export_names);
            index = index.wrapping_add(SourceTextModuleInfo::kRegularExportLength as i32);
            // Collect the export names.
            let mut i: i32 = 0;
            while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                it, next,
            ) {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    export_names.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        AstRawString::string(
                            (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(
                                &raw const it,
                            ))
                            .second)
                                .export_name,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    kDefaultMode,
                );
                i = i.wrapping_add(1);
                __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut it);
            }
            // Continue with the next distinct key.
        }
        ZoneVector::<Handle<Object>>::internal_resize_usize_f005b(&raw mut data, index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                index as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        for i in 0..index {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                (*ZoneVector::<Handle<Object>>::op_index(&raw mut data, i as usize)).internal_op_deref_const_2e33d(),
                kDefaultMode,
            );
        }
        result
    }

    pub unsafe fn SerializeRegularExports_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
    ) -> DirectHandle<FixedArray> {
        // We serialize regular exports in a way that lets us later iterate over their
        // local names and for each local name immediately access all its export
        // names.  (Regular exports have neither import name nor module request.)

        let mut data = ZoneVector::<Handle<Object>>::internal_new_usize_Zone_ptr_70770(
            (SourceTextModuleInfo::kRegularExportLength as usize)
                .wrapping_mul(multimap_c7b2::__Cr_size_const_9618a(&raw const (*this).regular_exports_.base)),
            zone,
        );
        let mut index: i32 = 0;
        let mut it = multimap_c7b2::__Cr_begin_const_8918a(&raw const (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            it,
            multimap_c7b2::__Cr_end_const_fa16b(&raw const (*this).regular_exports_.base),
        ) {
            // Find out how many export names this local name has.
            let mut next = it;
            let mut count: i32 = 0;
            loop {
                __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut next);
                count = count.wrapping_add(1);
                if !(__Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                    next,
                    multimap_c7b2::__Cr_end_const_fa16b(&raw const (*this).regular_exports_.base),
                ) && (*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(
                    &raw const next,
                ))
                .first
                    == (*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                        .first)
                {
                    break;
                }
            }
            let export_names =
                FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    count as u32,
                    allocation_type::kOld,
                    AllocationHint::new(),
                );
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLocalNameOffset) as usize,
            ) = Handle::<Object>::new_T_172::<InternalizedString>(AstRawString::string(
                (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                    .second)
                    .local_name,
            ));
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportCellIndexOffset) as usize,
            ) = Handle::<Object>::new_T_172::<Smi>(handle_Smi_LocalIsolate_ptr(
                Smi::FromInt(
                    (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(&raw const it))
                        .second)
                        .cell_index,
                ),
                isolate,
            ));
            *ZoneVector::<Handle<Object>>::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportExportNamesOffset) as usize,
            ) = Handle::<Object>::new_T_172::<FixedArray>(export_names);
            index = index.wrapping_add(SourceTextModuleInfo::kRegularExportLength as i32);
            // Collect the export names.
            let mut i: i32 = 0;
            while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                it, next,
            ) {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    export_names.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        AstRawString::string(
                            (*(*__map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_arrow_const_d574b(
                                &raw const it,
                            ))
                            .second)
                                .export_name,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    kDefaultMode,
                );
                i = i.wrapping_add(1);
                __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut it);
            }
            // Continue with the next distinct key.
        }
        ZoneVector::<Handle<Object>>::internal_resize_usize_f005b(&raw mut data, index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                index as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        for i in 0..index {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                (*ZoneVector::<Handle<Object>>::op_index(&raw mut data, i as usize)).internal_op_deref_const_2e33d(),
                kDefaultMode,
            );
        }
        result
    }

    /// Find any implicitly indirect exports and make them explicit.
    ///
    /// An explicitly indirect export is an export entry arising from an export
    /// statement of the following form:
    ///   export {a as c} from "X";
    /// An implicitly indirect export corresponds to
    ///   export {b as c};
    /// in the presence of an import statement of the form
    ///   import {a as b} from "X";
    /// This function finds such implicitly indirect export entries and rewrites
    /// them by filling in the import name and module request, as well as nulling
    /// out the local name.  Effectively, it turns
    ///   import {a as b} from "X"; export {b as c};
    /// into:
    ///   import {a as b} from "X"; export {a as c} from "X";
    /// (The import entry is never deleted.)
    pub unsafe fn MakeIndirectExportsExplicit(this: *mut Self, mut zone: *mut Zone) {
        let mut it = multimap_c7b2::__Cr_begin_3e4ee(&raw mut (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            it,
            multimap_c7b2::__Cr_end_55f0d(&raw mut (*this).regular_exports_.base),
        ) {
            let mut entry = (*__map_iterator::<__tree_iterator_d174>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            let ReExport = SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda {
                entry: &raw mut entry,
                this_: this,
                zone: &raw mut zone,
                it: &raw mut it,
            };
            let import = map_7e33::find_AstRawString_ptr_ref(
                &raw mut (*this).regular_imports_.base,
                &raw const (*entry).local_name,
            );
            if __Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                import,
                map_7e33::end(&raw mut (*this).regular_imports_.base),
            ) {
                SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda::call(
                    &raw const ReExport,
                    (*__map_iterator::<__tree_iterator_d174>::__Cr_op_arrow_const_f7497(&raw const import)).second,
                );
            } else {
                let ns_import = map_40e3::find_AstRawString_ptr_ref(
                    &raw mut (*this).namespace_imports_.base,
                    &raw const (*entry).local_name,
                );
                if (*v8_flags.p()).js_esm_ns_reexport.to_bool()
                    && __Cr_op_ne_T_T_c0603::<
                        *const AstRawString,
                        *const SourceTextModuleDescriptor_Entry,
                        __tree_node_c9a1,
                    >(ns_import, map_40e3::end(&raw mut (*this).namespace_imports_.base))
                {
                    // Found a namespace re-export.
                    SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda::call(
                        &raw const ReExport,
                        (*__map_iterator::<__tree_iterator_f7aa>::__Cr_op_arrow_const_f7497(&raw const ns_import))
                            .second,
                    );
                } else {
                    __map_iterator::<__tree_iterator_d174>::op_post_inc(&raw mut it, 0);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda {
    pub entry: *mut *mut SourceTextModuleDescriptor_Entry,
    pub this_: *mut SourceTextModuleDescriptor,
    pub zone: *mut *mut Zone,
    pub it: *mut __map_iterator<__tree_iterator_d174>,
}

impl SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, import_entry: *const SourceTextModuleDescriptor_Entry) {
        // Found an indirect export.  Patch export entry and move it from regular
        // to special.
        (**(*this).entry).import_name = (*import_entry).import_name;
        (**(*this).entry).module_request = (*import_entry).module_request;
        // Hack: When the indirect export cannot be resolved, we want the error
        // message to point at the import statement, not at the export statement.
        // Therefore we overwrite [entry]'s location here.  Note that Validate()
        // has already checked for duplicate exports, so it's guaranteed that we
        // won't need to report any error pointing at the (now lost) export
        // location.
        (**(*this).entry).location = (*import_entry).location;
        (**(*this).entry).local_name = std::ptr::null::<AstRawString>();
        SourceTextModuleDescriptor::AddSpecialExport((*this).this_, *(*this).entry, *(*this).zone);
        *(*this).it =
            multimap_c7b2::erase___map_iterator_4512(&raw mut (*(*this).this_).regular_exports_.base, *(*this).it);
    }
}

impl SourceTextModuleDescriptor {
    pub unsafe fn GetCellIndexKind(cell_index: i32) -> SourceTextModuleDescriptor_CellIndexKind {
        if cell_index > 0 {
            return Self::kExport;
        }
        if cell_index < 0 {
            return Self::kImport;
        }
        Self::kInvalid
    }

    /// Assign a cell_index of -1,-2,... to regular imports.
    /// Assign a cell_index of +1,+2,... to regular (local) exports.
    /// Assign a cell_index of 0 to anything else.
    pub unsafe fn AssignCellIndices(this: *mut Self) {
        let mut export_index: i32 = 1;
        let mut it = multimap_c7b2::__Cr_begin_3e4ee(&raw mut (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            it,
            multimap_c7b2::__Cr_end_55f0d(&raw mut (*this).regular_exports_.base),
        ) {
            let current_key = (*__map_iterator::<__tree_iterator_d174>::__Cr_op_arrow_const_f7497(&raw const it)).first;
            // This local name may be exported under multiple export names.  Assign the
            // same index to each such entry.
            loop {
                let entry = (*__map_iterator::<__tree_iterator_d174>::__Cr_op_arrow_const_f7497(&raw const it)).second;
                (*entry).cell_index = export_index;
                __map_iterator::<__tree_iterator_d174>::op_post_inc(&raw mut it, 0);
                if !(__Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
                    it,
                    multimap_c7b2::__Cr_end_55f0d(&raw mut (*this).regular_exports_.base),
                ) && (*__map_iterator::<__tree_iterator_d174>::__Cr_op_arrow_const_f7497(&raw const it)).first
                    == current_key)
                {
                    break;
                }
            }
            export_index = export_index.wrapping_add(1);
        }
        let mut import_index: i32 = -1;
        let mut begin_1 = map_7e33::begin(&raw mut (*this).regular_imports_.base);
        let end_1 = map_7e33::end(&raw mut (*this).regular_imports_.base);
        while __Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_1, end_1,
        ) {
            let elem = __map_iterator::<__tree_iterator_d174>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>;
            let entry = (*elem).second;
            (*entry).cell_index = import_index;
            import_index = import_index.wrapping_sub(1);
            __map_iterator::<__tree_iterator_d174>::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn BetterDuplicate(
    candidate: *const SourceTextModuleDescriptor_Entry,
    export_names: *mut ZoneMap_cf99,
    mut current_duplicate: *const SourceTextModuleDescriptor_Entry,
) -> *const SourceTextModuleDescriptor_Entry {
    let insert_result = map_ea5a::insert_28d2(
        export_names as *mut map_ea5a,
        &mut __Cr_make_pair_T_T_525_9be21::<*const AstRawString, *const SourceTextModuleDescriptor_Entry>(
            (*candidate).export_name,
            candidate,
        ),
    );
    if insert_result.second {
        return current_duplicate;
    }
    if current_duplicate.is_null() {
        current_duplicate =
            (*__map_iterator::<__tree_iterator_f7aa>::__Cr_op_arrow_const_f7497(&raw const insert_result.first)).second;
    }
    if (*candidate).location.beg_pos > (*current_duplicate).location.beg_pos { candidate } else { current_duplicate }
}

impl SourceTextModuleDescriptor {
    /// If there are multiple export entries with the same export name, return the
    /// last of them (in source order).  Otherwise return nullptr.
    pub unsafe fn FindDuplicateExport(this: *const Self, zone: *mut Zone) -> *const SourceTextModuleDescriptor_Entry {
        let mut duplicate: *const SourceTextModuleDescriptor_Entry =
            std::ptr::null::<SourceTextModuleDescriptor_Entry>();
        rt::local!(export_names, ZoneMap_cf99);
        ZoneMap_cf99::ctor(export_names, zone);
        let _export_names = rt::guard(export_names);
        let mut begin_1 = multimap_c7b2::__Cr_begin_const_8918a(&raw const (*this).regular_exports_.base);
        let end_1 = multimap_c7b2::__Cr_end_const_fa16b(&raw const (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_1, end_1,
        ) {
            let elem =
                __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            duplicate = BetterDuplicate((*elem).second, export_names, duplicate);
            __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut begin_1);
        }
        for entry in rt::values(
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::begin_const(&raw const (*this).special_exports_),
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::end_const(&raw const (*this).special_exports_),
        ) {
            if (*entry).export_name.is_null() {
                // Star export.
                continue;
            }
            duplicate = BetterDuplicate(entry, export_names, duplicate);
        }
        duplicate
    }

    /// Check if module is well-formed and report error if not.
    /// Also canonicalize indirect exports.
    pub unsafe fn Validate(
        this: *mut Self,
        module_scope: *mut ModuleScope,
        error_handler: *mut PendingCompilationErrorHandler,
        zone: *mut Zone,
    ) -> bool {
        // Report error iff there are duplicate exports.
        let entry = Self::FindDuplicateExport(this, zone);
        if !entry.is_null() {
            PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
                error_handler,
                (*entry).location.beg_pos,
                (*entry).location.end_pos,
                message_template::kDuplicateExport,
                (*entry).export_name,
            );
            return false;
        }
        // Report error iff there are exports of non-existent local names.
        let mut begin_1 = multimap_c7b2::__Cr_begin_3e4ee(&raw mut (*this).regular_exports_.base);
        let end_1 = multimap_c7b2::__Cr_end_55f0d(&raw mut (*this).regular_exports_.base);
        while __Cr_op_ne_T_T_c0603::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_1, end_1,
        ) {
            let elem = __map_iterator::<__tree_iterator_d174>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>;
            let entry = (*elem).second as *const SourceTextModuleDescriptor_Entry;
            let var = Scope::LookupLocal(module_scope as *mut Scope, (*entry).local_name);
            if var.is_null() {
                PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
                    error_handler,
                    (*entry).location.beg_pos,
                    (*entry).location.end_pos,
                    message_template::kModuleExportUndefined,
                    (*entry).local_name,
                );
                return false;
            }
            Variable::set_is_used(var);
            __map_iterator::<__tree_iterator_d174>::op_inc(&raw mut begin_1);
        }
        Self::MakeIndirectExportsExplicit(this, zone);
        Self::AssignCellIndices(this);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor {
    pub module_requests_: ZoneSet_83d4,
    pub special_exports_: ZoneVector<*const SourceTextModuleDescriptor_Entry>,
    pub namespace_imports_: ZoneMap_2290,
    pub regular_exports_: ZoneMultimap_eec4,
    pub regular_imports_: ZoneMap_ccce,
}

impl SourceTextModuleDescriptor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneSet_83d4::ctor(&raw mut (*this).module_requests_, zone);
        (*this).special_exports_ = ZoneVector::<*const SourceTextModuleDescriptor_Entry>::new(zone);
        ZoneMap_2290::ctor(&raw mut (*this).namespace_imports_, zone);
        ZoneMultimap_eec4::ctor(&raw mut (*this).regular_exports_, zone);
        ZoneMap_ccce::ctor(&raw mut (*this).regular_imports_, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor_Entry {
    pub location: Scanner_Location,
    pub export_name: *const AstRawString,
    pub local_name: *const AstRawString,
    pub import_name: *const AstRawString,
    /// The module_request value records the order in which modules are
    /// requested. It also functions as an index into the SourceTextModuleInfo's
    /// array of module specifiers and into the Module's array of requested
    /// modules.  A negative value means no module request.
    pub module_request: i32,
    /// Import/export entries that are associated with a MODULE-allocated
    /// variable (i.e. regular_imports and regular_exports after Validate) use
    /// the cell_index value to encode the location of their cell.  During
    /// variable allocation, this will be be copied into the variable's index
    /// field.
    /// Entries that are not associated with a MODULE-allocated variable have
    /// GetCellIndexKind(cell_index) == kInvalid.
    pub cell_index: i32,
}

impl SourceTextModuleDescriptor_Entry {
    /// TODO(neis): Remove local_name component?
    #[inline]
    pub unsafe fn new(loc: Scanner_Location) -> Self {
        Self {
            location: loc,
            export_name: std::ptr::null::<AstRawString>(),
            local_name: std::ptr::null::<AstRawString>(),
            import_name: std::ptr::null::<AstRawString>(),
            module_request: -1,
            cell_index: 0,
        }
    }
}

pub type SourceTextModuleDescriptor_CellIndexKind = u32;
impl SourceTextModuleDescriptor {
    pub const kInvalid: SourceTextModuleDescriptor_CellIndexKind = 0;
    pub const kExport: SourceTextModuleDescriptor_CellIndexKind = 1;
    pub const kImport: SourceTextModuleDescriptor_CellIndexKind = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor_AstModuleRequest {
    pub specifier_: *const AstRawString,
    pub phase_: ModuleImportPhase,
    pub import_attributes_: *const ImportAttributes,
    /// The JS source code position of the request, used for reporting errors.
    pub position_: i32,
    /// The index at which we will place the request in SourceTextModuleInfo's
    /// module_requests FixedArray.
    pub index_: i32,
}

impl SourceTextModuleDescriptor_AstModuleRequest {
    #[inline]
    pub unsafe fn new(
        specifier: *const AstRawString,
        phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        position: i32,
        index: i32,
    ) -> Self {
        Self {
            specifier_: specifier,
            phase_: phase,
            import_attributes_: import_attributes,
            position_: position,
            index_: index,
        }
    }

    #[inline]
    pub unsafe fn specifier(this: *const Self) -> *const AstRawString { (*this).specifier_ }

    #[inline]
    pub unsafe fn import_attributes(this: *const Self) -> *const ImportAttributes { (*this).import_attributes_ }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase { (*this).phase_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 { (*this).index_ }
}

/// Custom content-based comparer for the below maps, to keep them stable
/// across parses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor_AstRawStringComparer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleDescriptor_ModuleRequestComparer {
    pub _empty: u8,
}

impl SourceTextModuleDescriptor {
    /// Module requests.
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> *const ZoneSet_83d4 { &raw const (*this).module_requests_ }

    /// Namespace imports.
    #[inline]
    pub unsafe fn namespace_imports(this: *const Self) -> *const ZoneMap_2290 { &raw const (*this).namespace_imports_ }

    /// All the remaining imports, indexed by local name.
    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> *const ZoneMap_ccce { &raw const (*this).regular_imports_ }

    /// Star exports and explicitly indirect exports.
    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> *const ZoneVector<*const SourceTextModuleDescriptor_Entry> {
        &raw const (*this).special_exports_
    }

    /// All the remaining exports, indexed by local name.
    /// After canonicalization (see Validate), these are exactly the local exports.
    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> *const ZoneMultimap_eec4 { &raw const (*this).regular_exports_ }

    #[inline]
    pub unsafe fn AddRegularExport(this: *mut Self, mut entry: *mut SourceTextModuleDescriptor_Entry) {
        multimap_c7b2::emplace_7ab2(
            &raw mut (*this).regular_exports_.base,
            &raw mut (*entry).local_name,
            &raw mut entry,
        );
    }

    #[inline]
    pub unsafe fn AddSpecialExport(this: *mut Self, entry: *const SourceTextModuleDescriptor_Entry, zone: *mut Zone) {
        ZoneVector::<*const SourceTextModuleDescriptor_Entry>::internal_push_back_T_8c5cf(
            &raw mut (*this).special_exports_,
            &raw const entry,
        );
    }

    #[inline]
    pub unsafe fn AddRegularImport(this: *mut Self, mut entry: *mut SourceTextModuleDescriptor_Entry) -> bool {
        map_7e33::emplace_3dd1(&raw mut (*this).regular_imports_.base, &raw mut (*entry).local_name, &raw mut entry)
            .second
    }

    #[inline]
    pub unsafe fn AddNamespaceImport(
        this: *mut Self,
        mut entry: *const SourceTextModuleDescriptor_Entry,
        zone: *mut Zone,
    ) -> bool {
        map_40e3::emplace_7e26(&raw mut (*this).namespace_imports_.base, &raw const (*entry).local_name, &raw mut entry)
            .second
    }

    #[inline]
    pub unsafe fn AddModuleRequest(
        this: *mut Self,
        specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        import_attributes: *const ImportAttributes,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) -> i32 {
        let module_requests_count = set_e53c::__Cr_size_const_bb77d(&raw const (*this).module_requests_.base) as i32;
        let it = set_e53c::insert_AstModuleRequest_ptr_ref(
            &raw mut (*this).module_requests_.base,
            &mut (Zone::internal_New_T_102_41a51::<SourceTextModuleDescriptor_AstModuleRequest>(
                zone,
                SourceTextModuleDescriptor_AstModuleRequest::new(
                    specifier,
                    import_phase,
                    import_attributes,
                    specifier_loc.beg_pos,
                    module_requests_count,
                ),
            ) as *const SourceTextModuleDescriptor_AstModuleRequest),
        )
        .first;
        SourceTextModuleDescriptor_AstModuleRequest::index(*__tree_const_iterator_aa6b::__Cr_op_deref_const_5e1ef(
            &raw const it,
        ))
    }
}

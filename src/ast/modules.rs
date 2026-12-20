// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/modules.cc, src/ast/modules.h

use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__tree::__tree_const_iterator_aa6b;
use crate::src::copies::lib::__utility::pair::{make_pair_b710, pair_const_AstRawString_ptr_Entry_ptr};
use crate::src::copies::lib::map::{
    __map_const_iterator_b41e, __map_const_iterator_e014, __map_iterator_1271, __map_iterator_4512, map_40e3, map_7e33,
    map_ea5a, map_ff67, multimap_c7b2, op_ne___map_const_iterator_b41e_ref, op_ne___map_const_iterator_e014_ref,
    op_ne___map_iterator_1271_ref, op_ne___map_iterator_4512_ref,
};
use crate::src::copies::lib::set::set_e53c;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_ModuleRequest, DirectHandle_SourceTextModuleInfoEntry, DirectHandle_String_,
    DirectHandle_Union_String__Undefined, Handle_Object, Handle_Union_String__Undefined, handle_Smi,
    handle_Smi_LocalIsolate_ptr,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_2290, ZoneMap_ccce, ZoneMap_cf99, ZoneMultimap_eec4, ZoneSet_83d4, ZoneVector_Handle_Object,
    ZoneVector_const_Entry_ptr,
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
        while op_ne___map_const_iterator_b41e_ref(
            lhsIt,
            map_ff67::cend(&raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(lhs)).base.base),
        ) && op_ne___map_const_iterator_b41e_ref(
            rhsIt,
            map_ff67::cend(&raw const (*SourceTextModuleDescriptor_AstModuleRequest::import_attributes(rhs)).base.base),
        ) {
            let assertion_key_comparison = AstRawString::Compare(
                (*__map_const_iterator_b41e::op_arrow(&raw const lhsIt)).first,
                (*__map_const_iterator_b41e::op_arrow(&raw const rhsIt)).first,
            );
            if assertion_key_comparison != 0 {
                return assertion_key_comparison < 0;
            }
            let assertion_value_comparison = AstRawString::Compare(
                (*__map_const_iterator_b41e::op_arrow(&raw const lhsIt)).second.first,
                (*__map_const_iterator_b41e::op_arrow(&raw const rhsIt)).second.first,
            );
            if assertion_value_comparison != 0 {
                return assertion_value_comparison < 0;
            }
            __map_const_iterator_b41e::op_inc(&raw mut lhsIt);
            __map_const_iterator_b41e::op_inc(&raw mut rhsIt);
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
        let entry = Zone::internal_New_Entry_Location_ref_Location_ref_102_ec6dd(zone, &raw const loc);
        (*entry).local_name = local_name;
        (*entry).import_name = import_name;
        (*entry).module_request =
            Self::AddModuleRequest(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::AddRegularImport(this, entry)
    }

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
        let entry = Zone::internal_New_Entry_Location_ref_Location_ref_102_ec6dd(zone, &raw const loc);
        (*entry).local_name = local_name;
        (*entry).module_request =
            Self::AddModuleRequest(this, specifier, import_phase, import_attributes, specifier_loc, zone);
        Self::AddNamespaceImport(this, entry, zone)
    }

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

    pub unsafe fn AddExport(
        this: *mut Self,
        local_name: *const AstRawString,
        export_name: *const AstRawString,
        mut loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        let entry = Zone::internal_New_Entry_Location_ref_Location_ref_102_9c3c8(zone, &raw mut loc);
        (*entry).export_name = export_name;
        (*entry).local_name = local_name;
        Self::AddRegularExport(this, entry);
    }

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
        let entry = Zone::internal_New_Entry_Location_ref_Location_ref_102_ec6dd(zone, &raw const loc);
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

    pub unsafe fn AddStarExport(
        this: *mut Self,
        specifier: *const AstRawString,
        import_attributes: *const ImportAttributes,
        loc: Scanner_Location,
        specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) {
        let entry = Zone::internal_New_Entry_Location_ref_Location_ref_102_ec6dd(zone, &raw const loc);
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
        return Handle_Union_String__Undefined::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
    }
    Handle_Union_String__Undefined::new_InternalizedString(AstRawString::string(s))
}

pub unsafe fn ToStringOrUndefined_LocalIsolate(
    isolate: *mut LocalIsolate,
    s: *const AstRawString,
) -> Handle_Union_String__Undefined {
    if s.is_null() {
        return Handle_Union_String__Undefined::new_Undefined(FactoryBase_LocalFactory::undefined_value(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
        ));
    }
    Handle_Union_String__Undefined::new_InternalizedString(AstRawString::string(s))
}

impl SourceTextModuleDescriptor_AstModuleRequest {
    pub unsafe fn Serialize_Isolate(this: *const Self, isolate: *mut Isolate) -> DirectHandle_ModuleRequest {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            map_ff67::size(&raw const (*Self::import_attributes(this)).base.base)
                .wrapping_mul(ModuleRequest::kAttributeEntrySize) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let raw_import_attributes: Tagged_FixedArray = import_attributes_array.op_deref();
        let mut i: i32 = 0;
        let mut iter = map_ff67::cbegin(&raw const (*Self::import_attributes(this)).base.base);
        while op_ne___map_const_iterator_b41e_ref(
            iter,
            map_ff67::cend(&raw const (*Self::import_attributes(this)).base.base),
        ) {
            TaggedArrayBase_FixedArray_Object::set(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string((*__map_const_iterator_b41e::op_arrow(&raw const iter)).first)
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(1) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string((*__map_const_iterator_b41e::op_arrow(&raw const iter)).second.first)
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(2) as u32,
                Smi::FromInt((*__map_const_iterator_b41e::op_arrow(&raw const iter)).second.second.beg_pos),
            );
            __map_const_iterator_b41e::op_inc(&raw mut iter);
            i = i.wrapping_add(ModuleRequest::kAttributeEntrySize as i32);
        }
        DirectHandle_ModuleRequest::new_ModuleRequest(ModuleRequest::New_Isolate(
            isolate,
            DirectHandle_String_::new_InternalizedString(AstRawString::string(Self::specifier(this))),
            (*this).phase_,
            import_attributes_array,
            Self::position(this),
        ))
    }

    pub unsafe fn Serialize_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> DirectHandle_ModuleRequest {
        // The import attributes will be stored in this array in the form:
        // [key1, value1, location1, key2, value2, location2, ...]
        let import_attributes_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            map_ff67::size(&raw const (*Self::import_attributes(this)).base.base)
                .wrapping_mul(ModuleRequest::kAttributeEntrySize) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let raw_import_attributes: Tagged_FixedArray = import_attributes_array.op_deref();
        let mut i: i32 = 0;
        let mut iter = map_ff67::cbegin(&raw const (*Self::import_attributes(this)).base.base);
        while op_ne___map_const_iterator_b41e_ref(
            iter,
            map_ff67::cend(&raw const (*Self::import_attributes(this)).base.base),
        ) {
            TaggedArrayBase_FixedArray_Object::set(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string((*__map_const_iterator_b41e::op_arrow(&raw const iter)).first)
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(1) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    AstRawString::string((*__map_const_iterator_b41e::op_arrow(&raw const iter)).second.first)
                        .op_deref()
                        .base
                        .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                raw_import_attributes.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(2) as u32,
                Smi::FromInt((*__map_const_iterator_b41e::op_arrow(&raw const iter)).second.second.beg_pos),
            );
            __map_const_iterator_b41e::op_inc(&raw mut iter);
            i = i.wrapping_add(ModuleRequest::kAttributeEntrySize as i32);
        }
        DirectHandle_ModuleRequest::new_ModuleRequest(ModuleRequest::New_LocalIsolate(
            isolate,
            DirectHandle_String_::new_InternalizedString(AstRawString::string(Self::specifier(this))),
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
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        rt::check!(Smi::IsValid_i32((*this).module_request), V8_Fatal, c"Smi::IsValid(module_request)");
        DirectHandle_SourceTextModuleInfoEntry::new_SourceTextModuleInfoEntry(SourceTextModuleInfoEntry::New_Isolate(
            isolate,
            DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_Isolate(
                isolate,
                (*this).export_name,
            )),
            DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_Isolate(
                isolate,
                (*this).local_name,
            )),
            DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_Isolate(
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
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        rt::check!(Smi::IsValid_i32((*this).module_request), V8_Fatal, c"Smi::IsValid(module_request)");
        DirectHandle_SourceTextModuleInfoEntry::new_SourceTextModuleInfoEntry(
            SourceTextModuleInfoEntry::New_LocalIsolate(
                isolate,
                DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_LocalIsolate(
                    isolate,
                    (*this).export_name,
                )),
                DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_LocalIsolate(
                    isolate,
                    (*this).local_name,
                )),
                DirectHandle_Union_String__Undefined::new_Union_String__Undefined(ToStringOrUndefined_LocalIsolate(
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
    ) -> DirectHandle_FixedArray {
        let mut data = ZoneVector_Handle_Object::new_usize(
            (SourceTextModuleInfo::kRegularExportLength as usize)
                .wrapping_mul(multimap_c7b2::size(&raw const (*this).regular_exports_.base)),
            zone,
        );
        let mut index: i32 = 0;
        let mut it = multimap_c7b2::begin_const(&raw const (*this).regular_exports_.base);
        while op_ne___map_const_iterator_e014_ref(
            it,
            multimap_c7b2::end_const(&raw const (*this).regular_exports_.base),
        ) {
            // Find out how many export names this local name has.
            let mut next = it;
            let mut count: i32 = 0;
            loop {
                __map_const_iterator_e014::op_inc(&raw mut next);
                count = count.wrapping_add(1);
                if !(op_ne___map_const_iterator_e014_ref(
                    next,
                    multimap_c7b2::end_const(&raw const (*this).regular_exports_.base),
                ) && (*__map_const_iterator_e014::op_arrow(&raw const next)).first
                    == (*__map_const_iterator_e014::op_arrow(&raw const it)).first)
                {
                    break;
                }
            }
            let export_names = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                count as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLocalNameOffset) as usize,
            ) = Handle_Object::new_InternalizedString(AstRawString::string(
                (*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).local_name,
            ));
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportCellIndexOffset) as usize,
            ) = Handle_Object::new_Smi(handle_Smi(
                Smi::FromInt((*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).cell_index),
                isolate,
            ));
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportExportNamesOffset) as usize,
            ) = Handle_Object::new_FixedArray(export_names);
            index = (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLength) as i32;
            // Collect the export names.
            let mut i: i32 = 0;
            while op_ne___map_const_iterator_e014_ref(it, next) {
                TaggedArrayBase_FixedArray_Object::set(
                    export_names.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        AstRawString::string(
                            (*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).export_name,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                i = i.wrapping_add(1);
                __map_const_iterator_e014::op_inc(&raw mut it);
            }
        }
        ZoneVector_Handle_Object::resize(&raw mut data, index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            index as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        for i in 0..index {
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*ZoneVector_Handle_Object::op_index(&raw mut data, i as usize)).op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        result
    }

    pub unsafe fn SerializeRegularExports_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
    ) -> DirectHandle_FixedArray {
        let mut data = ZoneVector_Handle_Object::new_usize(
            (SourceTextModuleInfo::kRegularExportLength as usize)
                .wrapping_mul(multimap_c7b2::size(&raw const (*this).regular_exports_.base)),
            zone,
        );
        let mut index: i32 = 0;
        let mut it = multimap_c7b2::begin_const(&raw const (*this).regular_exports_.base);
        while op_ne___map_const_iterator_e014_ref(
            it,
            multimap_c7b2::end_const(&raw const (*this).regular_exports_.base),
        ) {
            // Find out how many export names this local name has.
            let mut next = it;
            let mut count: i32 = 0;
            loop {
                __map_const_iterator_e014::op_inc(&raw mut next);
                count = count.wrapping_add(1);
                if !(op_ne___map_const_iterator_e014_ref(
                    next,
                    multimap_c7b2::end_const(&raw const (*this).regular_exports_.base),
                ) && (*__map_const_iterator_e014::op_arrow(&raw const next)).first
                    == (*__map_const_iterator_e014::op_arrow(&raw const it)).first)
                {
                    break;
                }
            }
            let export_names = FactoryBase_LocalFactory::NewFixedArray(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                count as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLocalNameOffset) as usize,
            ) = Handle_Object::new_InternalizedString(AstRawString::string(
                (*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).local_name,
            ));
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportCellIndexOffset) as usize,
            ) = Handle_Object::new_Smi(handle_Smi_LocalIsolate_ptr(
                Smi::FromInt((*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).cell_index),
                isolate,
            ));
            *ZoneVector_Handle_Object::op_index(
                &raw mut data,
                (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportExportNamesOffset) as usize,
            ) = Handle_Object::new_FixedArray(export_names);
            index = (index as u32).wrapping_add(SourceTextModuleInfo::kRegularExportLength) as i32;
            // Collect the export names.
            let mut i: i32 = 0;
            while op_ne___map_const_iterator_e014_ref(it, next) {
                TaggedArrayBase_FixedArray_Object::set(
                    export_names.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i as u32,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        AstRawString::string(
                            (*(*__map_const_iterator_e014::op_arrow(&raw const it)).second).export_name,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                i = i.wrapping_add(1);
                __map_const_iterator_e014::op_inc(&raw mut it);
            }
        }
        ZoneVector_Handle_Object::resize(&raw mut data, index as usize);
        // We cannot create the FixedArray earlier because we only now know the
        // precise size.
        let result = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            index as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        for i in 0..index {
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*ZoneVector_Handle_Object::op_index(&raw mut data, i as usize)).op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        result
    }

    pub unsafe fn MakeIndirectExportsExplicit(this: *mut Self, mut zone: *mut Zone) {
        let mut it = multimap_c7b2::begin(&raw mut (*this).regular_exports_.base);
        while op_ne___map_iterator_4512_ref(it, multimap_c7b2::end(&raw mut (*this).regular_exports_.base)) {
            let mut entry = (*__map_iterator_4512::op_arrow(&raw const it)).second;
            let ReExport = SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda {
                entry: &raw mut entry,
                this_: this,
                zone: &raw mut zone,
                it: &raw mut it,
            };
            let import = map_7e33::find(&raw mut (*this).regular_imports_.base, &raw const (*entry).local_name);
            if op_ne___map_iterator_4512_ref(import, map_7e33::end(&raw mut (*this).regular_imports_.base)) {
                SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda::call(
                    &raw const ReExport,
                    (*__map_iterator_4512::op_arrow(&raw const import)).second,
                );
            } else {
                let ns_import =
                    map_40e3::find(&raw mut (*this).namespace_imports_.base, &raw const (*entry).local_name);
                if (*v8_flags.p()).js_esm_ns_reexport.to_bool()
                    && op_ne___map_iterator_1271_ref(ns_import, map_40e3::end(&raw mut (*this).namespace_imports_.base))
                {
                    // Found a namespace re-export.
                    SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda::call(
                        &raw const ReExport,
                        (*__map_iterator_1271::op_arrow(&raw const ns_import)).second,
                    );
                } else {
                    __map_iterator_4512::op_post_inc(&raw mut it, 0);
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
    pub it: *mut __map_iterator_4512,
}

impl SourceTextModuleDescriptor_MakeIndirectExportsExplicit_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, import_entry: *const SourceTextModuleDescriptor_Entry) {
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
        *(*this).it = multimap_c7b2::erase(&raw mut (*(*this).this_).regular_exports_.base, *(*this).it);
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

    pub unsafe fn AssignCellIndices(this: *mut Self) {
        let mut export_index: i32 = 1;
        let mut it = multimap_c7b2::begin(&raw mut (*this).regular_exports_.base);
        while op_ne___map_iterator_4512_ref(it, multimap_c7b2::end(&raw mut (*this).regular_exports_.base)) {
            let current_key = (*__map_iterator_4512::op_arrow(&raw const it)).first;
            // This local name may be exported under multiple export names.  Assign the
            // same index to each such entry.
            loop {
                let entry = (*__map_iterator_4512::op_arrow(&raw const it)).second;
                (*entry).cell_index = export_index;
                __map_iterator_4512::op_post_inc(&raw mut it, 0);
                if !(op_ne___map_iterator_4512_ref(it, multimap_c7b2::end(&raw mut (*this).regular_exports_.base))
                    && (*__map_iterator_4512::op_arrow(&raw const it)).first == current_key)
                {
                    break;
                }
            }
            export_index = export_index.wrapping_add(1);
        }
        let mut import_index: i32 = -1;
        let mut begin_1 = map_7e33::begin(&raw mut (*this).regular_imports_.base);
        let end_1 = map_7e33::end(&raw mut (*this).regular_imports_.base);
        while op_ne___map_iterator_4512_ref(begin_1, end_1) {
            let elem: *const pair_const_AstRawString_ptr_Entry_ptr = __map_iterator_4512::op_deref(&raw const begin_1);
            let entry = (*elem).second;
            (*entry).cell_index = import_index;
            import_index = import_index.wrapping_sub(1);
            __map_iterator_4512::op_inc(&raw mut begin_1);
        }
    }
}

pub unsafe fn BetterDuplicate(
    candidate: *const SourceTextModuleDescriptor_Entry,
    export_names: *mut ZoneMap_cf99,
    mut current_duplicate: *const SourceTextModuleDescriptor_Entry,
) -> *const SourceTextModuleDescriptor_Entry {
    let insert_result =
        map_ea5a::insert_28d2(export_names as *mut map_ea5a, &mut make_pair_b710((*candidate).export_name, candidate));
    if insert_result.second {
        return current_duplicate;
    }
    if current_duplicate.is_null() {
        current_duplicate = (*__map_iterator_1271::op_arrow(&raw const insert_result.first)).second;
    }
    if (*candidate).location.beg_pos > (*current_duplicate).location.beg_pos { candidate } else { current_duplicate }
}

impl SourceTextModuleDescriptor {
    pub unsafe fn FindDuplicateExport(this: *const Self, zone: *mut Zone) -> *const SourceTextModuleDescriptor_Entry {
        let mut duplicate: *const SourceTextModuleDescriptor_Entry =
            std::ptr::null::<SourceTextModuleDescriptor_Entry>();
        let mut export_names = rt::room!(ZoneMap_cf99);
        ZoneMap_cf99::ctor(&raw mut export_names, zone);
        let _export_names = rt::guard(&raw mut export_names);
        let mut begin_1 = multimap_c7b2::begin_const(&raw const (*this).regular_exports_.base);
        let end_1 = multimap_c7b2::end_const(&raw const (*this).regular_exports_.base);
        while op_ne___map_const_iterator_e014_ref(begin_1, end_1) {
            let elem: *const pair_const_AstRawString_ptr_Entry_ptr =
                __map_const_iterator_e014::op_deref(&raw const begin_1);
            duplicate = BetterDuplicate((*elem).second, &raw mut export_names, duplicate);
            __map_const_iterator_e014::op_inc(&raw mut begin_1);
        }
        for entry in rt::values(
            ZoneVector_const_Entry_ptr::begin(&raw const (*this).special_exports_),
            ZoneVector_const_Entry_ptr::end(&raw const (*this).special_exports_),
        ) {
            if (*entry).export_name.is_null() {
                continue;
            }
            duplicate = BetterDuplicate(entry, &raw mut export_names, duplicate);
        }
        duplicate
    }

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
        let mut begin_1 = multimap_c7b2::begin(&raw mut (*this).regular_exports_.base);
        let end_1 = multimap_c7b2::end(&raw mut (*this).regular_exports_.base);
        while op_ne___map_iterator_4512_ref(begin_1, end_1) {
            let elem: *const pair_const_AstRawString_ptr_Entry_ptr = __map_iterator_4512::op_deref(&raw const begin_1);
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
            __map_iterator_4512::op_inc(&raw mut begin_1);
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
    pub special_exports_: ZoneVector_const_Entry_ptr,
    pub namespace_imports_: ZoneMap_2290,
    pub regular_exports_: ZoneMultimap_eec4,
    pub regular_imports_: ZoneMap_ccce,
}

impl SourceTextModuleDescriptor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneSet_83d4::ctor(&raw mut (*this).module_requests_, zone);
        (*this).special_exports_ = ZoneVector_const_Entry_ptr::new(zone);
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
    // The module_request value records the order in which modules are
    // requested. It also functions as an index into the SourceTextModuleInfo's
    // array of module specifiers and into the Module's array of requested
    // modules.  A negative value means no module request.
    pub module_request: i32,
    // Import/export entries that are associated with a MODULE-allocated
    // variable (i.e. regular_imports and regular_exports after Validate) use
    // the cell_index value to encode the location of their cell.  During
    // variable allocation, this will be be copied into the variable's index
    // field.
    // Entries that are not associated with a MODULE-allocated variable have
    // GetCellIndexKind(cell_index) == kInvalid.
    pub cell_index: i32,
}

impl SourceTextModuleDescriptor_Entry {
    // TODO(neis): Remove local_name component?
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
    // The JS source code position of the request, used for reporting errors.
    pub position_: i32,
    // The index at which we will place the request in SourceTextModuleInfo's
    // module_requests FixedArray.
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

// Custom content-based comparer for the below maps, to keep them stable
// across parses.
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
    // Module requests.
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> *const ZoneSet_83d4 { &raw const (*this).module_requests_ }

    // Namespace imports.
    #[inline]
    pub unsafe fn namespace_imports(this: *const Self) -> *const ZoneMap_2290 { &raw const (*this).namespace_imports_ }

    // All the remaining imports, indexed by local name.
    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> *const ZoneMap_ccce { &raw const (*this).regular_imports_ }

    // Star exports and explicitly indirect exports.
    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> *const ZoneVector_const_Entry_ptr {
        &raw const (*this).special_exports_
    }

    // All the remaining exports, indexed by local name.
    // After canonicalization (see Validate), these are exactly the local exports.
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
        ZoneVector_const_Entry_ptr::push_back(&raw mut (*this).special_exports_, &raw const entry);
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
        mut specifier: *const AstRawString,
        import_phase: ModuleImportPhase,
        mut import_attributes: *const ImportAttributes,
        mut specifier_loc: Scanner_Location,
        zone: *mut Zone,
    ) -> i32 {
        let mut module_requests_count = set_e53c::size(&raw const (*this).module_requests_.base) as i32;
        let it = set_e53c::insert(
            &raw mut (*this).module_requests_.base,
            &mut (Zone::New_AstModuleRequest_b3a2(
                zone,
                &raw mut specifier,
                &raw const import_phase,
                &raw mut import_attributes,
                &raw mut specifier_loc.beg_pos,
                &raw mut module_requests_count,
            ) as *const SourceTextModuleDescriptor_AstModuleRequest),
        )
        .first;
        SourceTextModuleDescriptor_AstModuleRequest::index(*__tree_const_iterator_aa6b::op_deref(&raw const it))
    }
}

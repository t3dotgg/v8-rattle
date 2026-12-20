// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-display-names-inl.h, src/objects/js-display-names.cc, src/objects/js-display-names.h

use crate::imports::{
    build, canonicalize, createInstance_UDisplayContext_ptr, ctor_i8_ptr_i32_EInvariant,
    ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, forLanguageTag, getBaseName, getFieldDisplayName,
    icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42, icu_78_ctor_00728, icu_78_ctor_Locale_ref_4c688,
    icu_78_ctor_i8_ptr_0e3bd, icu_78_dtor_64fab, setRegion, setScript, setToBogus, strcmp,
};
use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_maybe::{Just_UnicodeString, Just_UnicodeString_148, Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{unique_ptr_DateTimePatternGenerator, unique_ptr_LocaleDisplayNames};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::set::set_string;
use crate::lib::span::{__Cr_span_af3c9, span_const_string_view};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locdspnm::{LocaleDisplayNames, LocaleDisplayNames_vtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{
    UDISPCTX_CAPITALIZATION_NONE, UDISPCTX_DIALECT_NAMES, UDISPCTX_LENGTH_FULL, UDISPCTX_LENGTH_SHORT,
    UDISPCTX_NO_SUBSTITUTE, UDISPCTX_STANDARD_NAMES, UDISPCTX_SUBSTITUTE, UDisplayContext,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{
    UDATPG_ABBREVIATED, UDATPG_DAYPERIOD_FIELD, UDATPG_DAY_FIELD, UDATPG_ERA_FIELD, UDATPG_FIELD_COUNT,
    UDATPG_HOUR_FIELD, UDATPG_MINUTE_FIELD, UDATPG_MONTH_FIELD, UDATPG_NARROW, UDATPG_QUARTER_FIELD,
    UDATPG_SECOND_FIELD, UDATPG_WEEKDAY_FIELD, UDATPG_WEEK_OF_YEAR_FIELD, UDATPG_WIDE, UDATPG_YEAR_FIELD,
    UDATPG_ZONE_FIELD, UDateTimePGDisplayWidth, UDateTimePatternField,
};
use crate::src::base::bit_field::{
    BitField_CallFeedbackContent_2_1, BitField_LanguageDisplay_3_1, BitField_i32_0_2, base_kShift_185f4,
    base_kShift_26d4c, base_kShift_e82a8,
};
use crate::src::base::lazy_instance::LazyInstanceImpl_5e58;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::array::{
    to_array_const_string_view_2, to_array_const_string_view_3, to_array_const_string_view_6,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::intl_objects::{Intl, Intl_AvailableLocales, Intl_ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{GetOptionsObject, GetStringOption_span_const_string_view};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

impl JSDisplayNames {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn internal(this: *const Self) -> internal_Tagged_c3d49<CppGCManaged<DisplayNamesInternal>> {
        internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManaged<DisplayNamesInternal>, CppGCManaged<DisplayNamesInternal>>(
            (*this).internal_.internal_load_const_2c95f(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: internal_Tagged_c3d49<CppGCManaged<DisplayNamesInternal>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<DisplayNamesInternal>>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).internal_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDisplayNames_Flags { (*this).flags_.internal_load_const_32ff1() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDisplayNames_Flags) {
        SmiBitFieldMember::<JSDisplayNames_Flags>::internal_store_Flags_024da(&raw mut (*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, style: JSDisplayNames_Style) {
        Self::set_flags(this, Self::flags(this).with_style(style));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSDisplayNames_Style { Self::flags(this).style() }

    #[inline]
    pub unsafe fn set_fallback(this: *mut Self, fallback: JSDisplayNames_Fallback) {
        Self::set_flags(this, Self::flags(this).with_fallback(fallback));
    }

    #[inline]
    pub unsafe fn fallback(this: *const Self) -> JSDisplayNames_Fallback { Self::flags(this).fallback() }

    #[inline]
    pub unsafe fn set_language_display(this: *mut Self, language_display: JSDisplayNames_LanguageDisplay) {
        Self::set_flags(this, Self::flags(this).with_language_display(language_display));
    }

    #[inline]
    pub unsafe fn language_display(this: *const Self) -> JSDisplayNames_LanguageDisplay {
        Self::flags(this).language_display()
    }
}

/// Type: identifying the types of the display names.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
pub type Type = i32;
pub mod type_ {
    pub const kUndefined: i32 = 0;
    pub const kLanguage: i32 = 1;
    pub const kRegion: i32 = 2;
    pub const kScript: i32 = 3;
    pub const kCurrency: i32 = 4;
    pub const kCalendar: i32 = 5;
    pub const kDateTimeField: i32 = 6;
}

pub unsafe fn IsUnicodeScriptSubtag(value: *const basic_string<i8>) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    {
        rt::temp!(t_1, Locale);
        build(t_1.p(), setScript(builder, StringPiece::new_string_ref(value)), &raw mut status);
        t_1.live();
    }
    U_SUCCESS(status) != 0
}

pub unsafe fn IsUnicodeRegionSubtag(value: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(value) {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    {
        rt::temp!(t_1, Locale);
        build(t_1.p(), setRegion(builder, StringPiece::new_string_ref(value)), &raw mut status);
        t_1.live();
    }
    U_SUCCESS(status) != 0
}

pub unsafe fn ToUDisplayContext(style: JSDisplayNames_Style) -> UDisplayContext {
    match style {
        js_display_names_style::kLong => return UDISPCTX_LENGTH_FULL,
        js_display_names_style::kShort | js_display_names_style::kNarrow => return UDISPCTX_LENGTH_SHORT,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Abstract class for all different types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayNamesInternal_vtable {
    pub destroy: unsafe fn(*mut DisplayNamesInternal),
    pub delete: unsafe fn(*mut DisplayNamesInternal),
    pub type_: unsafe fn(*const DisplayNamesInternal) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const DisplayNamesInternal),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const DisplayNamesInternal, *mut Isolate, *const i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayNamesInternal {
    pub vptr: *const rt::Table,
}

pub static DisplayNamesInternal_VTABLE: rt::Const<(rt::VTable<DisplayNamesInternal_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisplayNamesInternal_vtable {
            destroy: DisplayNamesInternal::dtor,
            delete: |p0| unsafe {
                DisplayNamesInternal::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: |p0| rt::pure_virtual(),
            locale: |p0, p1| rt::pure_virtual(),
            of: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl DisplayNamesInternal {
    pub const kTypeID: ManagedTypeId = managed_type_id::kDisplayNamesInternal;

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const DisplayNamesInternal_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNamesCommon {
    pub base: DisplayNamesInternal,
    pub ldn_: unique_ptr_LocaleDisplayNames,
    pub style_: JSDisplayNames_Style,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNamesCommon_vtable {
    pub destroy: unsafe fn(*mut LocaleDisplayNamesCommon),
    pub delete: unsafe fn(*mut LocaleDisplayNamesCommon),
    pub type_: unsafe fn(*const LocaleDisplayNamesCommon) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const LocaleDisplayNamesCommon),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const LocaleDisplayNamesCommon, *mut Isolate, *const i8),
}

pub static LocaleDisplayNamesCommon_VTABLE: rt::Const<(rt::VTable<LocaleDisplayNamesCommon_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocaleDisplayNamesCommon_vtable {
            destroy: LocaleDisplayNamesCommon::dtor,
            delete: |p0| unsafe {
                LocaleDisplayNamesCommon::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: |p0| rt::pure_virtual(),
            locale: LocaleDisplayNamesCommon::locale,
            of: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl LocaleDisplayNamesCommon {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNames_Style, fallback: bool, dialect: bool) -> Self {
        let mut this =
            Self { base: DisplayNamesInternal::new(), ldn_: unique_ptr_LocaleDisplayNames::new_157(), style_: style };
        this.base.vptr = &raw const LocaleDisplayNamesCommon_VTABLE.0.0.slots as *const rt::Table;
        let sub: UDisplayContext = if fallback { UDISPCTX_SUBSTITUTE } else { UDISPCTX_NO_SUBSTITUTE };
        let dialect_context: UDisplayContext = if dialect { UDISPCTX_DIALECT_NAMES } else { UDISPCTX_STANDARD_NAMES };
        let mut display_context: [UDisplayContext; 4] =
            [ToUDisplayContext(this.style_), dialect_context, UDISPCTX_CAPITALIZATION_NONE, sub];
        unique_ptr_LocaleDisplayNames::reset_LocaleDisplayNames_ptr(
            &raw mut this.ldn_,
            createInstance_UDisplayContext_ptr(locale, &raw mut display_context as *mut UDisplayContext, 4),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const LocaleDisplayNamesCommon_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_LocaleDisplayNames::__Cr_dtor_381b2(&raw mut (*this).ldn_);
        DisplayNamesInternal::dtor(this as *mut DisplayNamesInternal);
    }

    #[inline]
    pub unsafe fn locale(ret: *mut Locale, this: *const Self) {
        let this_1 = (*this).ldn_.op_arrow() as *const LocaleDisplayNames;
        icu_78_ctor_Locale_ref_4c688(ret, ((**(this_1 as *const *const LocaleDisplayNames_vtable)).getLocale)(this_1));
    }

    #[inline]
    pub unsafe fn locale_display_names(this: *const Self) -> *mut LocaleDisplayNames { (*this).ldn_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageNames {
    pub base: LocaleDisplayNamesCommon,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageNames_vtable {
    pub destroy: unsafe fn(*mut LanguageNames),
    pub delete: unsafe fn(*mut LanguageNames),
    pub type_: unsafe fn(*const LanguageNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const LanguageNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const LanguageNames, *mut Isolate, *const i8),
}

pub static LanguageNames_VTABLE: rt::Const<(rt::VTable<LanguageNames_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageNames_vtable {
        destroy: LanguageNames::dtor,
        delete: |p0| unsafe {
            LanguageNames::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: LanguageNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: LanguageNames::of,
    },
},));

impl LanguageNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNames_Style, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const LanguageNames_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocaleDisplayNamesCommon::dtor(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"language".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut status = U_ZERO_ERROR;
        // 1.a If code does not match the unicode_language_id production, throw a
        // RangeError exception.
        rt::local!(tagLocale, Locale);
        forLanguageTag(
            tagLocale,
            {
                rt::local!(v_1, StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(v_1, code);
                *v_1
            },
            &raw mut status,
        );
        let _tagLocale = rt::guard(tagLocale);
        rt::local!(l, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            l,
            getBaseName(tagLocale),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        let _l = rt::guard(l);
        if U_FAILURE(status) != 0
            || Locale::op_ne(tagLocale, l)
            || !JSLocale::StartsWithUnicodeLanguageId(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                code,
            ))
        {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        // 1.b If IsStructurallyValidLanguageTag(code) is false, throw a RangeError
        // exception.

        // 1.c Set code to CanonicalizeUnicodeLocaleId(code).
        canonicalize(l, &raw mut status);
        let mut checked = rt::room!(basic_string<i8>);
        Locale::toLanguageTag_string(&raw mut checked, l, &raw mut status);
        let _checked = rt::guard(&raw mut checked);
        if U_FAILURE(status) != 0 {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        rt::local!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_2 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_2 as *const *const LocaleDisplayNames_vtable)).localeDisplayName_2)(
            this_2,
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const checked),
            result,
        );
        Just_UnicodeString(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionNames {
    pub base: LocaleDisplayNamesCommon,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionNames_vtable {
    pub destroy: unsafe fn(*mut RegionNames),
    pub delete: unsafe fn(*mut RegionNames),
    pub type_: unsafe fn(*const RegionNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const RegionNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const RegionNames, *mut Isolate, *const i8),
}

pub static RegionNames_VTABLE: rt::Const<(rt::VTable<RegionNames_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionNames_vtable {
        destroy: RegionNames::dtor,
        delete: |p0| unsafe {
            RegionNames::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: RegionNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: RegionNames::of,
    },
},));

impl RegionNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNames_Style, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const RegionNames_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocaleDisplayNamesCommon::dtor(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"region".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::local!(code_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(code_str, code, rt::zeroed!(allocator<i8>));
        let _code_str = rt::guard(code_str);
        if !IsUnicodeRegionSubtag(code_str) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        rt::local!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).regionDisplayName)(
            this_1,
            <basic_string<i8>>::__Cr_c_str_const_e0295(code_str),
            result,
        );
        Just_UnicodeString(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptNames {
    pub base: LocaleDisplayNamesCommon,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptNames_vtable {
    pub destroy: unsafe fn(*mut ScriptNames),
    pub delete: unsafe fn(*mut ScriptNames),
    pub type_: unsafe fn(*const ScriptNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const ScriptNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const ScriptNames, *mut Isolate, *const i8),
}

pub static ScriptNames_VTABLE: rt::Const<(rt::VTable<ScriptNames_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptNames_vtable {
        destroy: ScriptNames::dtor,
        delete: |p0| unsafe {
            ScriptNames::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: ScriptNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: ScriptNames::of,
    },
},));

impl ScriptNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNames_Style, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const ScriptNames_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocaleDisplayNamesCommon::dtor(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"script".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::local!(code_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(code_str, code, rt::zeroed!(allocator<i8>));
        let _code_str = rt::guard(code_str);
        if !IsUnicodeScriptSubtag(code_str) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        rt::local!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).scriptDisplayName)(
            this_1,
            <basic_string<i8>>::__Cr_c_str_const_e0295(code_str),
            result,
        );
        Just_UnicodeString(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames {
    pub base: LocaleDisplayNamesCommon,
    pub key_: basic_string<i8>,
    pub prevent_fallback_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames_vtable {
    pub destroy: unsafe fn(*mut KeyValueDisplayNames),
    pub delete: unsafe fn(*mut KeyValueDisplayNames),
    pub type_: unsafe fn(*const KeyValueDisplayNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const KeyValueDisplayNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const KeyValueDisplayNames, *mut Isolate, *const i8),
}

pub static KeyValueDisplayNames_VTABLE: rt::Const<(rt::VTable<KeyValueDisplayNames_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: KeyValueDisplayNames_vtable {
            destroy: KeyValueDisplayNames::dtor,
            delete: |p0| unsafe {
                KeyValueDisplayNames::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: KeyValueDisplayNames::type_,
            locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
            of: KeyValueDisplayNames::of,
        },
    },));

impl KeyValueDisplayNames {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNames_Style,
        fallback: bool,
        dialect: bool,
        key: *const i8,
        prevent_fallback: bool,
    ) {
        *(this as *mut LocaleDisplayNamesCommon) = LocaleDisplayNamesCommon::new(locale, style, fallback, dialect);
        (*this).base.base.vptr = &raw const KeyValueDisplayNames_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::ctor_0(&raw mut (*this).key_, key, rt::zeroed!(allocator<i8>));
        (*this).prevent_fallback_ = prevent_fallback;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const KeyValueDisplayNames_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).key_);
        LocaleDisplayNamesCommon::dtor(this as *mut LocaleDisplayNamesCommon);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).key_)
    }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::local!(code_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(code_str, code, rt::zeroed!(allocator<i8>));
        let _code_str = rt::guard(code_str);
        rt::local!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).keyValueDisplayName)(
            this_1,
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).key_),
            <basic_string<i8>>::__Cr_c_str_const_e0295(code_str),
            result,
        );
        // Work around the issue that the keyValueDisplayNames ignore no
        // substitution and always fallback.
        if {
            rt::temp!(t_2, UnicodeString);
            (*this).prevent_fallback_
                && UnicodeString::length(result) == 3
                && <basic_string<i8>>::__Cr_length_const_f9999(code_str) == 3
                && UnicodeString::op_eq(result, {
                    ctor_i8_ptr_i32_EInvariant(
                        t_2.p(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(code_str),
                        -1,
                        UnicodeString::kInvariant,
                    );
                    t_2.live()
                })
        } {
            setToBogus(result);
        }
        Just_UnicodeString(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyNames {
    pub base: KeyValueDisplayNames,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyNames_vtable {
    pub destroy: unsafe fn(*mut CurrencyNames),
    pub delete: unsafe fn(*mut CurrencyNames),
    pub type_: unsafe fn(*const CurrencyNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const CurrencyNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const CurrencyNames, *mut Isolate, *const i8),
}

pub static CurrencyNames_VTABLE: rt::Const<(rt::VTable<CurrencyNames_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CurrencyNames_vtable {
        destroy: CurrencyNames::dtor,
        delete: |p0| unsafe {
            CurrencyNames::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: |p0| unsafe { KeyValueDisplayNames::type_(p0 as *const KeyValueDisplayNames) },
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: CurrencyNames::of,
    },
},));

impl CurrencyNames {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNames_Style,
        fallback: bool,
        dialect: bool,
    ) {
        KeyValueDisplayNames::ctor(
            this as *mut KeyValueDisplayNames,
            locale,
            style,
            fallback,
            dialect,
            c"currency".as_ptr(),
            fallback == false,
        );
        *(this as *mut *const rt::Table) = &raw const CurrencyNames_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyValueDisplayNames::dtor(this as *mut KeyValueDisplayNames); }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::local!(code_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(code_str, code, rt::zeroed!(allocator<i8>));
        let _code_str = rt::guard(code_str);
        if !Intl::IsWellFormedCurrency(<basic_string<i8>>::to_string_view(code_str)) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        KeyValueDisplayNames::of(ret, this as *const KeyValueDisplayNames, isolate, code);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarNames {
    pub base: KeyValueDisplayNames,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarNames_vtable {
    pub destroy: unsafe fn(*mut CalendarNames),
    pub delete: unsafe fn(*mut CalendarNames),
    pub type_: unsafe fn(*const CalendarNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const CalendarNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const CalendarNames, *mut Isolate, *const i8),
}

pub static CalendarNames_VTABLE: rt::Const<(rt::VTable<CalendarNames_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CalendarNames_vtable {
        destroy: CalendarNames::dtor,
        delete: |p0| unsafe {
            CalendarNames::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: |p0| unsafe { KeyValueDisplayNames::type_(p0 as *const KeyValueDisplayNames) },
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: CalendarNames::of,
    },
},));

impl CalendarNames {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNames_Style,
        fallback: bool,
        dialect: bool,
    ) {
        KeyValueDisplayNames::ctor(
            this as *mut KeyValueDisplayNames,
            locale,
            style,
            fallback,
            dialect,
            c"calendar".as_ptr(),
            false,
        );
        *(this as *mut *const rt::Table) = &raw const CalendarNames_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyValueDisplayNames::dtor(this as *mut KeyValueDisplayNames); }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::local!(code_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(code_str, code, rt::zeroed!(allocator<i8>));
        let _code_str = rt::guard(code_str);
        if !Intl::IsWellFormedCalendar(<basic_string<i8>>::to_string_view(code_str)) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        KeyValueDisplayNames::of(
            ret,
            this as *const KeyValueDisplayNames,
            isolate,
            if strcmp(code, c"gregory".as_ptr()) == 0 {
                c"gregorian".as_ptr()
            } else if strcmp(code, c"ethioaa".as_ptr()) == 0 {
                c"ethiopic-amete-alem".as_ptr()
            } else {
                code
            },
        );
    }
}

pub unsafe fn StyleToUDateTimePGDisplayWidth(style: JSDisplayNames_Style) -> UDateTimePGDisplayWidth {
    match style {
        js_display_names_style::kLong => return UDATPG_WIDE,
        js_display_names_style::kShort => return UDATPG_ABBREVIATED,
        js_display_names_style::kNarrow => return UDATPG_NARROW,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn StringToUDateTimePatternField(code: *const i8) -> UDateTimePatternField {
    match *code.add(0) as u8 {
        b'd' => {
            if strcmp(code, c"day".as_ptr()) == 0 {
                return UDATPG_DAY_FIELD;
            }
            if strcmp(code, c"dayPeriod".as_ptr()) == 0 {
                return UDATPG_DAYPERIOD_FIELD;
            }
        }
        b'e' => {
            if strcmp(code, c"era".as_ptr()) == 0 {
                return UDATPG_ERA_FIELD;
            }
        }
        b'h' => {
            if strcmp(code, c"hour".as_ptr()) == 0 {
                return UDATPG_HOUR_FIELD;
            }
        }
        b'm' => {
            if strcmp(code, c"minute".as_ptr()) == 0 {
                return UDATPG_MINUTE_FIELD;
            }
            if strcmp(code, c"month".as_ptr()) == 0 {
                return UDATPG_MONTH_FIELD;
            }
        }
        b'q' => {
            if strcmp(code, c"quarter".as_ptr()) == 0 {
                return UDATPG_QUARTER_FIELD;
            }
        }
        b's' => {
            if strcmp(code, c"second".as_ptr()) == 0 {
                return UDATPG_SECOND_FIELD;
            }
        }
        b't' => {
            if strcmp(code, c"timeZoneName".as_ptr()) == 0 {
                return UDATPG_ZONE_FIELD;
            }
        }
        b'w' => {
            if strcmp(code, c"weekOfYear".as_ptr()) == 0 {
                return UDATPG_WEEK_OF_YEAR_FIELD;
            }
            if strcmp(code, c"weekday".as_ptr()) == 0 {
                return UDATPG_WEEKDAY_FIELD;
            }
        }
        b'y' => {
            if strcmp(code, c"year".as_ptr()) == 0 {
                return UDATPG_YEAR_FIELD;
            }
        }
        _ => {}
    }
    UDATPG_FIELD_COUNT
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeFieldNames {
    pub base: DisplayNamesInternal,
    pub locale_: Locale,
    pub width_: UDateTimePGDisplayWidth,
    pub generator_: unique_ptr_DateTimePatternGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeFieldNames_vtable {
    pub destroy: unsafe fn(*mut DateTimeFieldNames),
    pub delete: unsafe fn(*mut DateTimeFieldNames),
    pub type_: unsafe fn(*const DateTimeFieldNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const DateTimeFieldNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const DateTimeFieldNames, *mut Isolate, *const i8),
}

pub static DateTimeFieldNames_VTABLE: rt::Const<(rt::VTable<DateTimeFieldNames_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateTimeFieldNames_vtable {
            destroy: DateTimeFieldNames::dtor,
            delete: |p0| unsafe {
                DateTimeFieldNames::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: DateTimeFieldNames::type_,
            locale: DateTimeFieldNames::locale,
            of: DateTimeFieldNames::of,
        },
    },));

impl DateTimeFieldNames {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, locale: *const Locale, style: JSDisplayNames_Style, fallback: bool) {
        *(this as *mut DisplayNamesInternal) = DisplayNamesInternal::new();
        (*this).base.vptr = &raw const DateTimeFieldNames_VTABLE.0.0.slots as *const rt::Table;
        icu_78_ctor_Locale_ref_4c688(&raw mut (*this).locale_, locale);
        (*this).width_ = StyleToUDateTimePGDisplayWidth(style);
        (*this).generator_ = unique_ptr_DateTimePatternGenerator::new_157();
        let mut status = U_ZERO_ERROR;
        unique_ptr_DateTimePatternGenerator::reset_DateTimePatternGenerator_ptr(
            &raw mut (*this).generator_,
            icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(&raw const (*this).locale_, &raw mut status),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DateTimeFieldNames_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DateTimePatternGenerator::__Cr_dtor_bd626(&raw mut (*this).generator_);
        icu_78_dtor_64fab(&raw mut (*this).locale_);
        DisplayNamesInternal::dtor(this as *mut DisplayNamesInternal);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"dateTimeField".as_ptr() }

    #[inline]
    pub unsafe fn locale(ret: *mut Locale, this: *const Self) {
        icu_78_ctor_Locale_ref_4c688(ret, &raw const (*this).locale_);
    }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let field = StringToUDateTimePatternField(code);
        if field == UDATPG_FIELD_COUNT {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe::<UnicodeString>::v8_new_NullMaybeType_8672d(kNullMaybe);
            return;
        }
        {
            rt::temp!(t_1, UnicodeString);
            getFieldDisplayName(t_1.p(), (*this).generator_.op_arrow(), field, (*this).width_);
            Just_UnicodeString_148(ret, t_1.live());
        }
    }
}

pub unsafe fn CreateInternal(
    locale: *const Locale,
    style: JSDisplayNames_Style,
    type_: Type,
    fallback: bool,
    dialect: bool,
) -> *mut DisplayNamesInternal {
    match type_ {
        type_::kLanguage => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<LanguageNames>()) as *mut LanguageNames,
                LanguageNames::new(locale, style, fallback, dialect),
            ))
            .base
            .base
        }
        type_::kRegion => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<RegionNames>()) as *mut RegionNames,
                RegionNames::new(locale, style, fallback, false),
            ))
            .base
            .base
        }
        type_::kScript => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<ScriptNames>()) as *mut ScriptNames,
                ScriptNames::new(locale, style, fallback, false),
            ))
            .base
            .base
        }
        type_::kCurrency => {
            let p_4 = rt::operator_new(size_of::<CurrencyNames>()) as *mut CurrencyNames;
            CurrencyNames::ctor(p_4, locale, style, fallback, false);
            &raw mut (*p_4).base.base.base
        }
        type_::kCalendar => {
            let p_5 = rt::operator_new(size_of::<CalendarNames>()) as *mut CalendarNames;
            CalendarNames::ctor(p_5, locale, style, fallback, false);
            &raw mut (*p_5).base.base.base
        }
        type_::kDateTimeField => {
            let p_6 = rt::operator_new(size_of::<DateTimeFieldNames>()) as *mut DateTimeFieldNames;
            DateTimeFieldNames::ctor(p_6, locale, style, fallback);
            p_6 as *mut DisplayNamesInternal
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl JSDisplayNames {
    /// Creates display names object with properties derived from input
    /// locales and options.
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::local!(maybe_requested_locales, Maybe<vector_string>);
        Intl::CanonicalizeLocaleList(maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(maybe_requested_locales);
        if Maybe::<vector_string>::v8_IsEmpty_const_0dcf9(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::new_T_259::<Self>(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe::<vector_string>::v8_FromJust_const_754ca(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 4. Let options be ? GetOptionsObject(options).
        if !GetOptionsObject(isolate, input_options, service).internal_To_T_const_289_0bbc7(&raw mut options) {
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // Note: No need to create a record. It's not observable.
        // 5. Let opt be a new Record.

        // 6. Let localeData be %DisplayNames%.[[LocaleData]].

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_locale_matcher);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // «  ».
        // 9. Let r be ResolveLocale(%DisplayNames%.[[AvailableLocales]],
        //     requestedLocales, opt, %DisplayNames%.[[RelevantExtensionKeys]]).
        rt::local!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::temp!(t_1, Maybe<Intl_ResolvedLocale>);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::ctor(t_2.p());
                    t_2.live()
                },
            );
            !Maybe::<Intl_ResolvedLocale>::To_ResolvedLocale_ptr(t_1.live(), r)
        } {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        rt::local!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // 10. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<3>(&to_array_const_string_view_3(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"long".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"short".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"narrow".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<3>(&__Cr_array_b7f31::<i32, 3> {
                __elems_: [
                    js_display_names_style::kLong,
                    js_display_names_style::kShort,
                    js_display_names_style::kNarrow,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_display_names_style::kLong),
        );
        if maybe_style.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let style_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_style);
        // 11. Set displayNames.[[Style]] to style.

        // 12. Let type be ? GetOption(options, "type", "string", « "language",
        // "region", "script", "currency" , "calendar", "dateTimeField", "unit"»,
        // undefined).
        let maybe_type = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<6>(&to_array_const_string_view_6(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"language".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"region".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"script".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"currency".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"calendar".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dateTimeField".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<6>(&__Cr_array_b7f31::<i32, 6> {
                __elems_: [
                    type_::kLanguage,
                    type_::kRegion,
                    type_::kScript,
                    type_::kCurrency,
                    type_::kCalendar,
                    type_::kDateTimeField,
                ],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(type_::kUndefined),
        );
        if maybe_type.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let type_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_type);
        // 13. If type is undefined, throw a TypeError exception.
        if type_enum == type_::kUndefined {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kInvalidArgument)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        // 14. Set displayNames.[[Type]] to type.

        // 15. Let fallback be ? GetOption(options, "fallback", "string",
        //     « "code", "none" », "code").
        let maybe_fallback = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_fallback_string_617fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"code".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"none".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [js_display_names_fallback::kCode, js_display_names_fallback::kNone],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_display_names_fallback::kCode),
        );
        if maybe_fallback.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        let fallback_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_fallback);
        // 16. Set displayNames.[[Fallback]] to fallback.

        let mut language_display_enum = js_display_names_language_display::kDialect;
        // 24. Let languageDisplay be ? GetOption(options, "languageDisplay",
        // "string", « "dialect", "standard" », "dialect").
        let maybe_language_display = GetStringOption_span_const_string_view(
            isolate,
            options,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_languageDisplay_string_f92fd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            span_const_string_view::new_T_461::<2>(&to_array_const_string_view_2(&[
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dialect".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"standard".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            __Cr_span_af3c9::<i32, *const i32>::new_T_461::<2>(&__Cr_array_b7f31::<i32, 2> {
                __elems_: [js_display_names_language_display::kDialect, js_display_names_language_display::kStandard],
            }),
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(js_display_names_language_display::kDialect),
        );
        if maybe_language_display.v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Self>::new();
        }
        // 25. If type is "language", then
        if type_enum == type_::kLanguage {
            // a. Set displayNames.[[LanguageDisplay]] to languageDisplay.
            language_display_enum = Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_language_display);
        }
        // Set displayNames.[[Fallback]] to fallback.

        // 17. Set displayNames.[[Locale]] to the value of r.[[Locale]].

        // Let dataLocale be r.[[dataLocale]].

        // Let dataLocaleData be localeData.[[<dataLocale>]].

        // Let types be dataLocaleData.[[types]].

        // Assert: types is a Record (see 1.3.3).

        // Let typeFields be types.[[<type>]].

        // Assert: typeFields is a Record (see 1.3.3).

        // Let styleFields be typeFields.[[<style>]].

        // Assert: styleFields is a Record (see 1.3.3).

        // Set displayNames.[[Fields]] to styleFields.

        let mut internal = <shared_ptr<DisplayNamesInternal>>::new_DisplayNamesInternal_0(CreateInternal(
            icu_locale,
            style_enum,
            type_enum,
            fallback_enum == js_display_names_fallback::kCode,
            language_display_enum == js_display_names_language_display::kDialect,
        ));
        let _internal = rt::guard(&raw mut internal);
        if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<DisplayNamesInternal>(internal, std::ptr::null_mut::<rt::c_void>()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate), message_template::kIcuError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Self>::new_NullMaybeType(kNullMaybe);
        }
        let managed_internal = DirectHandle::<CppGCManaged<DisplayNamesInternal>>::internal_new_T_674_f08ef(
            CppGCManaged::<DisplayNamesInternal>::Create_shared_ptr_DisplayNamesInternal(
                isolate,
                0,
                <shared_ptr<DisplayNamesInternal>>::__Cr_new_T_8c1f9(&raw mut internal),
                allocation_type::kYoung,
            ),
        );
        let display_names =
            DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<JSObject, Self>(
                Factory::NewFastOrSlowJSObjectFromMap(factory, map),
                SourceLocation::CurrentIfDebug(),
            ));
        Self::set_flags(
            display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            JSDisplayNames_Flags::new(0),
        );
        Self::set_style(display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(), style_enum);
        Self::set_fallback(display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(), fallback_enum);
        Self::set_language_display(
            display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            language_display_enum,
        );
        Self::set_internal(
            display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_internal.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        // Return displayNames.
        MaybeDirectHandle::<Self>::new_T_259::<Self>(display_names)
    }

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn ResolvedOptions(isolate: *mut Isolate, display_names: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut internal = CppGCManaged::<DisplayNamesInternal>::ptr::<
            { TypeIdForManaged::<DisplayNamesInternal>::internal_value_95d6c },
        >(
            Self::internal(display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        rt::local!(maybe_locale, Maybe<basic_string<i8>>);
        {
            rt::temp!(t_1, Locale);
            let this_2 =
                CppGCManaged_Ptr::<DisplayNamesInternal>::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(this_2 as *const *const DisplayNamesInternal_vtable)).locale)(t_1.p(), this_2);
            Intl::ToLanguageTag(maybe_locale, t_1.live());
        }
        let _maybe_locale = rt::guard(maybe_locale);
        let locale: DirectHandle<String_> = {
            rt::temp!(t_3, basic_string<i8>);
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Maybe::<basic_string<i8>>::v8_FromJust_const_731d2(t_3.p(), maybe_locale);
                        t_3.live()
                    }),
                    allocation_type::kYoung,
                ),
            )
        };
        let style = DirectHandle::<String_>::internal_new_T_674_f08ef(Self::StyleAsString(
            display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ));
        let this_4 =
            CppGCManaged_Ptr::<DisplayNamesInternal>::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
        let type_ = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                ((**(this_4 as *const *const DisplayNamesInternal_vtable)).type_)(this_4),
                allocation_type::kYoung,
            ),
        );
        let fallback = DirectHandle::<String_>::internal_new_T_674_f08ef(Self::FallbackAsString(
            display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ));
        let language_display =
            Self::LanguageDisplayAsString(display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_locale_string_a0be2(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(locale),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_style_string_b38fd(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(style),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_type_string_1a9bb(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(type_),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_fallback_string_617fd(factory as *mut FactoryBase<Factory>),
            ),
            DirectHandle::<Object>::new_T_669::<String_>(fallback),
            v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        );
        if strcmp(c"language".as_ptr(), {
            let this_5 =
                CppGCManaged_Ptr::<DisplayNamesInternal>::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(this_5 as *const *const DisplayNamesInternal_vtable)).type_)(this_5)
        }) == 0
        {
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSObject>(options),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_languageDisplay_string_f92fd(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(language_display),
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            );
        }
        options
    }

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn Of(
        isolate: *mut Isolate,
        display_names: DirectHandle<Self>,
        code_obj: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut code = DirectHandle::<String_>::new();
        if !Object::ToString_Object_Handle(isolate, code_obj).internal_To_T_const_85_50569(&raw mut code) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let mut internal = CppGCManaged::<DisplayNamesInternal>::ptr::<
            { TypeIdForManaged::<DisplayNamesInternal>::internal_value_95d6c },
        >(
            Self::internal(display_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        rt::local!(maybe_result, Maybe<UnicodeString>);
        let this_1 =
            CppGCManaged_Ptr::<DisplayNamesInternal>::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
        ((**(this_1 as *const *const DisplayNamesInternal_vtable)).of)(
            maybe_result,
            this_1,
            isolate,
            rt::scoped(String_::ToCString(
                code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
        );
        let _maybe_result = rt::guard(maybe_result);
        if Maybe::<UnicodeString>::v8_IsEmpty_const_0dcf9(maybe_result) {
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(DirectHandle::<Object>::new());
        }
        rt::local!(result, UnicodeString);
        Maybe::<UnicodeString>::v8_FromJust_const_8edc8(result, maybe_result);
        let _result = rt::guard(result);
        if UnicodeString::isBogus(result) != 0 {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        MaybeDirectHandle::<Object>::new_T_263::<String_>(Intl::ToString(isolate, result).ToHandleChecked())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCalendar {
    pub _empty: u8,
}

impl CheckCalendar {
    #[inline]
    pub unsafe fn key() -> *const i8 { c"calendar".as_ptr() }

    #[inline]
    pub unsafe fn path() -> *const i8 { std::ptr::null::<i8>() }
}

impl JSDisplayNames {
    pub unsafe fn GetAvailableLocales() -> *const set_string {
        Intl_AvailableLocales::<CheckCalendar>::Get(LazyInstanceImpl_5e58::base_Pointer_7d5c5(
            JSDisplayNames_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSDisplayNames_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_5e58> =
    rt::Global::zeroed();

impl JSDisplayNames {
    pub unsafe fn StyleAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::style(this) {
            js_display_names_style::kLong => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_long_string_3756f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_display_names_style::kShort => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_short_string_8b845(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_display_names_style::kNarrow => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_narrow_string_dcee5(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn FallbackAsString(this: *const Self, isolate: *mut Isolate) -> Handle<String_> {
        match Self::fallback(this) {
            js_display_names_fallback::kCode => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_code_string_03576(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_display_names_fallback::kNone => {
                return Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_none_string_ffb67(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LanguageDisplayAsString(this: *const Self, isolate: *mut Isolate) -> DirectHandle<String_> {
        match Self::language_display(this) {
            js_display_names_language_display::kDialect => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_dialect_string_e58af(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            js_display_names_language_display::kStandard => {
                return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_standard_string_a77fc(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisplayNames {
    pub base: JSObject,
    pub internal_: TaggedMember<CppGCManaged<DisplayNamesInternal>>,
    pub flags_: SmiBitFieldMember<JSDisplayNames_Flags>,
}

/// Style: identifying the display names style used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
pub type JSDisplayNames_Style = i32;
pub mod js_display_names_style {
    /// Everything spelled out.
    pub const kLong: i32 = 0;
    /// Abbreviations used when possible.
    pub const kShort: i32 = 1;
    /// Use the shortest possible form.
    pub const kNarrow: i32 = 2;
}

/// Type: identifying the fallback of the display names.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
pub type JSDisplayNames_Fallback = i32;
pub mod js_display_names_fallback {
    pub const kCode: i32 = 0;
    pub const kNone: i32 = 1;
}

pub type JSDisplayNames_LanguageDisplay = i32;
pub mod js_display_names_language_display {
    pub const kDialect: i32 = 0;
    pub const kStandard: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisplayNames_Flags {
    pub base: BitFieldGroup<JSDisplayNames_Flags, u32>,
}

impl JSDisplayNames_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSDisplayNames_Style {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_14419 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_style(self, value: JSDisplayNames_Style) -> Self {
        self.base.internal_with_T_const_70_98db9::<0, 2, { BitField_i32_0_2::base_kMask_14419 }, { base_kShift_185f4 }>(
            value,
        )
    }

    #[inline]
    pub unsafe fn fallback(self) -> JSDisplayNames_Fallback {
        self.base.internal_get_const_64_83e79::<2, 1, { BitField_CallFeedbackContent_2_1::base_kMask_74831 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_fallback(self, value: JSDisplayNames_Fallback) -> Self {
        self.base.internal_with_T_const_70_98db9::<2, 1, { BitField_CallFeedbackContent_2_1::base_kMask_74831 }, { base_kShift_e82a8 }>(value)
    }

    #[inline]
    pub unsafe fn language_display(self) -> JSDisplayNames_LanguageDisplay {
        self.base.internal_get_const_64_83e79::<3, 1, { BitField_LanguageDisplay_3_1::base_kMask_42872 }, { base_kShift_26d4c }>()
    }

    #[inline]
    pub unsafe fn with_language_display(self, value: JSDisplayNames_LanguageDisplay) -> Self {
        self.base.internal_with_T_const_70_98db9::<3, 1, { BitField_LanguageDisplay_3_1::base_kMask_42872 }, { base_kShift_26d4c }>(value)
    }
}

impl JSDisplayNames {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

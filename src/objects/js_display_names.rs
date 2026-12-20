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
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Just_UnicodeString, Just_UnicodeString_148, Maybe_Fallback, Maybe_LanguageDisplay,
    Maybe_MatcherOption, Maybe_ResolvedLocale, Maybe_UnicodeString, Maybe_string, Maybe_vector_string, kNullMaybe,
    v8_Maybe_Style_6c9a7, v8_Maybe_Type_7f300,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{op_eq_DisplayNamesInternal, shared_ptr_DisplayNamesInternal};
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locdspnm::{LocaleDisplayNames, LocaleDisplayNames_vtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{
    UDISPCTX_CAPITALIZATION_NONE, UDISPCTX_DIALECT_NAMES, UDISPCTX_LENGTH_FULL, UDISPCTX_LENGTH_SHORT,
    UDISPCTX_NO_SUBSTITUTE, UDISPCTX_STANDARD_NAMES, UDISPCTX_SUBSTITUTE, UDisplayContext,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_SUCCESS, U_ZERO_ERROR};
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{
    UDATPG_ABBREVIATED, UDATPG_DAYPERIOD_FIELD, UDATPG_DAY_FIELD, UDATPG_ERA_FIELD, UDATPG_FIELD_COUNT,
    UDATPG_HOUR_FIELD, UDATPG_MINUTE_FIELD, UDATPG_MONTH_FIELD, UDATPG_NARROW, UDATPG_QUARTER_FIELD,
    UDATPG_SECOND_FIELD, UDATPG_WEEKDAY_FIELD, UDATPG_WEEK_OF_YEAR_FIELD, UDATPG_WIDE, UDATPG_YEAR_FIELD,
    UDATPG_ZONE_FIELD, UDateTimePGDisplayWidth, UDateTimePatternField,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::lazy_instance::LazyInstanceImpl_5e58;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_DateTimePatternGenerator, unique_ptr_LocaleDisplayNames};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Style_37929, __Cr_optional_Type_0495f, optional_Fallback, optional_LanguageDisplay,
};
use crate::src::copies::lib::array::{
    __Cr_array_Style_3_c2be5, array_Fallback_2, array_LanguageDisplay_2, array_Type_6, to_array_const_string_view_2,
    to_array_const_string_view_3, to_array_const_string_view_6,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_Style_c0c9a, __Cr_span_const_Type_d6991, span_const_Fallback, span_const_LanguageDisplay,
    span_const_string_view,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_985a, DirectHandle_JSDisplayNames, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_,
    Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSDisplayNames, MaybeDirectHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_9d481;
use crate::src::objects::casting::{Cast_60b8, Cast_JSDisplayNames_JSObject_Handle};
use crate::src::objects::intl_objects::{Intl, Intl_ResolvedLocale, internal_Intl_AvailableLocales_CheckCalendar_49476};
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged_DisplayNamesInternal, CppGCManaged_DisplayNamesInternal_Ptr};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::option_utils::{
    GetOptionsObject, GetStringOption_Fallback, GetStringOption_LanguageDisplay,
    internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b22c7,
    internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c081e,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_d84f};
use crate::src::objects::tagged_field::{TaggedMember_c12d, internal_SmiBitFieldMember_Flags_03d63};

impl JSDisplayNames {
    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged_d84f {
        Cast_60b8((*this).internal_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_internal(this: *mut Self, value: Tagged_d84f, mode: WriteBarrierMode) {
        TaggedMember_c12d::store(&raw mut (*this).internal_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDisplayNames_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDisplayNames_Flags) {
        internal_SmiBitFieldMember_Flags_03d63::store(&raw mut (*this).flags_, value);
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

// Type: identifying the types of the display names.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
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

pub unsafe fn IsUnicodeScriptSubtag(value: *const string) -> bool {
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    {
        rt::large_temp!(t_1, Locale);
        build(t_1.p(), setScript(builder, StringPiece::new_string_ref(value)), &raw mut status);
        t_1.live()
    };
    U_SUCCESS(status) != 0
}

pub unsafe fn IsUnicodeRegionSubtag(value: *const string) -> bool {
    if string::empty(value) {
        return false;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    rt::large!(builder, LocaleBuilder);
    icu_78_ctor_00728(builder);
    let _builder = rt::guard(builder);
    {
        rt::large_temp!(t_1, Locale);
        build(t_1.p(), setRegion(builder, StringPiece::new_string_ref(value)), &raw mut status);
        t_1.live()
    };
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

// Abstract class for all different types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayNamesInternal_vtable {
    pub destroy: unsafe fn(*mut DisplayNamesInternal),
    pub delete: unsafe fn(*mut DisplayNamesInternal),
    pub type_: unsafe fn(*const DisplayNamesInternal) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const DisplayNamesInternal),
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const DisplayNamesInternal, *mut Isolate, *const i8),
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const LocaleDisplayNamesCommon, *mut Isolate, *const i8),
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
            Self { base: DisplayNamesInternal::new(), ldn_: unique_ptr_LocaleDisplayNames::new_a281(), style_: style };
        this.base.vptr = &raw const LocaleDisplayNamesCommon_VTABLE.0.0.slots as *const rt::Table;
        let sub: UDisplayContext = if fallback { UDISPCTX_SUBSTITUTE } else { UDISPCTX_NO_SUBSTITUTE };
        let dialect_context: UDisplayContext = if dialect { UDISPCTX_DIALECT_NAMES } else { UDISPCTX_STANDARD_NAMES };
        let mut display_context: [UDisplayContext; 4] =
            [ToUDisplayContext(this.style_), dialect_context, UDISPCTX_CAPITALIZATION_NONE, sub];
        unique_ptr_LocaleDisplayNames::reset(
            &raw mut this.ldn_,
            createInstance_UDisplayContext_ptr(locale, &raw mut display_context as *mut UDisplayContext, 4),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const LocaleDisplayNamesCommon_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_LocaleDisplayNames::dtor(&raw mut (*this).ldn_);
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const LanguageNames, *mut Isolate, *const i8),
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        // 1.a If code does not match the unicode_language_id production, throw a
        // RangeError exception.
        rt::large!(tagLocale, Locale);
        forLanguageTag(
            tagLocale,
            {
                let mut v_1 = rt::room!(StringPiece);
                icu_78_ctor_i8_ptr_0e3bd(&raw mut v_1, code);
                v_1
            },
            &raw mut status,
        );
        let _tagLocale = rt::guard(tagLocale);
        rt::large!(l, Locale);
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
            || !JSLocale::StartsWithUnicodeLanguageId(string_view::__Cr_new_i8_ptr_1bb49(code))
        {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
            return;
        }
        // 1.c Set code to CanonicalizeUnicodeLocaleId(code).
        canonicalize(l, &raw mut status);
        let mut checked = rt::room!(string);
        Locale::toLanguageTag_string(&raw mut checked, l, &raw mut status);
        let _checked = rt::guard(&raw mut checked);
        if U_FAILURE(status) != 0 {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate___2), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
            return;
        }
        rt::large!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_2 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_2 as *const *const LocaleDisplayNames_vtable)).localeDisplayName_2)(
            this_2,
            string::c_str(&raw const checked),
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const RegionNames, *mut Isolate, *const i8),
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut code_str = rt::room!(string);
        string::ctor_0(&raw mut code_str, code, rt::zeroed!(allocator_i8));
        let _code_str = rt::guard(&raw mut code_str);
        if !IsUnicodeRegionSubtag(&raw const code_str) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
            return;
        }
        rt::large!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).regionDisplayName)(
            this_1,
            string::c_str(&raw const code_str),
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const ScriptNames, *mut Isolate, *const i8),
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut code_str = rt::room!(string);
        string::ctor_0(&raw mut code_str, code, rt::zeroed!(allocator_i8));
        let _code_str = rt::guard(&raw mut code_str);
        if !IsUnicodeScriptSubtag(&raw const code_str) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
            return;
        }
        rt::large!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).scriptDisplayName)(
            this_1,
            string::c_str(&raw const code_str),
            result,
        );
        Just_UnicodeString(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames {
    pub base: LocaleDisplayNamesCommon,
    pub key_: string,
    pub prevent_fallback_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames_vtable {
    pub destroy: unsafe fn(*mut KeyValueDisplayNames),
    pub delete: unsafe fn(*mut KeyValueDisplayNames),
    pub type_: unsafe fn(*const KeyValueDisplayNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const KeyValueDisplayNames),
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const KeyValueDisplayNames, *mut Isolate, *const i8),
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
        string::ctor_0(&raw mut (*this).key_, key, rt::zeroed!(allocator_i8));
        (*this).prevent_fallback_ = prevent_fallback;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const KeyValueDisplayNames_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).key_);
        LocaleDisplayNamesCommon::dtor(this as *mut LocaleDisplayNamesCommon);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).key_) }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut code_str = rt::room!(string);
        string::ctor_0(&raw mut code_str, code, rt::zeroed!(allocator_i8));
        let _code_str = rt::guard(&raw mut code_str);
        rt::large!(result, UnicodeString);
        UnicodeString::ctor(result);
        let _result = rt::guard(result);
        let this_1 = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(this_1 as *const *const LocaleDisplayNames_vtable)).keyValueDisplayName)(
            this_1,
            string::c_str(&raw const (*this).key_),
            string::c_str(&raw const code_str),
            result,
        );
        // Work around the issue that the keyValueDisplayNames ignore no
        // substitution and always fallback.
        if {
            rt::large_temp!(t_2, UnicodeString);
            (*this).prevent_fallback_
                && UnicodeString::length(result) == 3
                && string::length(&raw const code_str) == 3
                && UnicodeString::op_eq(result, {
                    ctor_i8_ptr_i32_EInvariant(
                        t_2.p(),
                        string::c_str(&raw const code_str),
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const CurrencyNames, *mut Isolate, *const i8),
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut code_str = rt::room!(string);
        string::ctor_0(&raw mut code_str, code, rt::zeroed!(allocator_i8));
        let _code_str = rt::guard(&raw mut code_str);
        if !Intl::IsWellFormedCurrency(string::to_string_view(&raw const code_str)) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const CalendarNames, *mut Isolate, *const i8),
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut code_str = rt::room!(string);
        string::ctor_0(&raw mut code_str, code, rt::zeroed!(allocator_i8));
        let _code_str = rt::guard(&raw mut code_str);
        if !Intl::IsWellFormedCalendar(string::to_string_view(&raw const code_str)) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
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
    pub of: unsafe fn(*mut Maybe_UnicodeString, *const DateTimeFieldNames, *mut Isolate, *const i8),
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
        (*this).generator_ = unique_ptr_DateTimePatternGenerator::new_fdb2();
        let mut status: UErrorCode = U_ZERO_ERROR;
        unique_ptr_DateTimePatternGenerator::reset(
            &raw mut (*this).generator_,
            icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(&raw const (*this).locale_, &raw mut status),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DateTimeFieldNames_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DateTimePatternGenerator::dtor(&raw mut (*this).generator_);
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
    pub unsafe fn of(ret: *mut Maybe_UnicodeString, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let field = StringToUDateTimePatternField(code);
        if field as i32 == UDATPG_FIELD_COUNT as i32 {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            *ret = Maybe_UnicodeString::new(kNullMaybe);
            return;
        }
        {
            rt::large_temp!(t_1, UnicodeString);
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
    // https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn New(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        locales: DirectHandle_Object,
        input_options: DirectHandle_Object,
        service: *const i8,
    ) -> MaybeDirectHandle_JSDisplayNames {
        let factory = Isolate::factory(isolate);
        let mut options = DirectHandle_JSReceiver::new();
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        let mut maybe_requested_locales = rt::room!(Maybe_vector_string);
        Intl::CanonicalizeLocaleList(&raw mut maybe_requested_locales, isolate, locales, false);
        let _maybe_requested_locales = rt::guard(&raw mut maybe_requested_locales);
        if Maybe_vector_string::IsEmpty(&raw const maybe_requested_locales) {
            return MaybeDirectHandle_JSDisplayNames::new_JSDisplayNames(DirectHandle_JSDisplayNames::new());
        }
        let mut requested_locales = rt::room!(vector_string);
        Maybe_vector_string::FromJust(&raw mut requested_locales, &raw const maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        if !GetOptionsObject(isolate, input_options, service).To_JSReceiver(&raw mut options) {
            return MaybeDirectHandle_JSDisplayNames::new_NullMaybeType(kNullMaybe);
        }
        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::GetLocaleMatcher(isolate, options, service);
        if maybe_locale_matcher.IsEmpty() {
            return MaybeDirectHandle_JSDisplayNames::new();
        }
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe_MatcherOption::FromJust(&raw const maybe_locale_matcher);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // «  ».
        // 9. Let r be ResolveLocale(%DisplayNames%.[[AvailableLocales]],
        //     requestedLocales, opt, %DisplayNames%.[[RelevantExtensionKeys]]).
        rt::large!(r, Intl_ResolvedLocale);
        Intl_ResolvedLocale::ctor(r);
        let _r = rt::guard(r);
        if {
            rt::temp!(t_2, set_string);
            rt::large_temp!(t_1, Maybe_ResolvedLocale);
            Intl::ResolveLocale(
                t_1.p(),
                isolate,
                Self::GetAvailableLocales(),
                &raw const requested_locales,
                matcher,
                {
                    set_string::__Cr_ctor_82420(t_2.p());
                    t_2.live()
                },
            );
            !Maybe_ResolvedLocale::To(t_1.live(), r)
        } {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDisplayNames::new_NullMaybeType(kNullMaybe);
        }
        rt::large!(icu_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(icu_locale, &raw const (*r).icu_locale);
        let _icu_locale = rt::guard(icu_locale);
        // 10. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b22c7(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::style_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_3(&to_array_const_string_view_3(&[
                string_view { __data_: c"long".as_ptr(), __size_: 4 },
                string_view { __data_: c"short".as_ptr(), __size_: 5 },
                string_view { __data_: c"narrow".as_ptr(), __size_: 6 },
            ])),
            __Cr_span_const_Style_c0c9a::new_Style_3(&__Cr_array_Style_3_c2be5 {
                __elems_: [
                    js_display_names_style::kLong,
                    js_display_names_style::kShort,
                    js_display_names_style::kNarrow,
                ],
            }),
            __Cr_optional_Style_37929::new_Style_0(js_display_names_style::kLong),
        );
        if maybe_style.IsEmpty() {
            return MaybeDirectHandle_JSDisplayNames::new();
        }
        let style_enum = v8_Maybe_Style_6c9a7::FromJust(&raw const maybe_style);
        // 12. Let type be ? GetOption(options, "type", "string", « "language",
        // "region", "script", "currency" , "calendar", "dateTimeField", "unit"»,
        // undefined).
        let maybe_type = internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c081e(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::type_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            service,
            span_const_string_view::new_string_view_6(&to_array_const_string_view_6(&[
                string_view { __data_: c"language".as_ptr(), __size_: 8 },
                string_view { __data_: c"region".as_ptr(), __size_: 6 },
                string_view { __data_: c"script".as_ptr(), __size_: 6 },
                string_view { __data_: c"currency".as_ptr(), __size_: 8 },
                string_view { __data_: c"calendar".as_ptr(), __size_: 8 },
                string_view { __data_: c"dateTimeField".as_ptr(), __size_: 13 },
            ])),
            __Cr_span_const_Type_d6991::new_Type_6(&array_Type_6 {
                __elems_: [
                    type_::kLanguage,
                    type_::kRegion,
                    type_::kScript,
                    type_::kCurrency,
                    type_::kCalendar,
                    type_::kDateTimeField,
                ],
            }),
            __Cr_optional_Type_0495f::new_Type_0(type_::kUndefined),
        );
        if maybe_type.IsEmpty() {
            return MaybeDirectHandle_JSDisplayNames::new();
        }
        let type_enum = v8_Maybe_Type_7f300::FromJust(&raw const maybe_type);
        // 13. If type is undefined, throw a TypeError exception.
        if type_enum == type_::kUndefined {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kInvalidArgument)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDisplayNames::new_NullMaybeType(kNullMaybe);
        }
        // 15. Let fallback be ? GetOption(options, "fallback", "string",
        //     « "code", "none" », "code").
        let maybe_fallback = GetStringOption_Fallback(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::fallback_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"code".as_ptr(), __size_: 4 },
                string_view { __data_: c"none".as_ptr(), __size_: 4 },
            ])),
            span_const_Fallback::new_Fallback_2(&array_Fallback_2 {
                __elems_: [js_display_names_fallback::kCode, js_display_names_fallback::kNone],
            }),
            optional_Fallback::new_Fallback_0(js_display_names_fallback::kCode),
        );
        if maybe_fallback.IsEmpty() {
            return MaybeDirectHandle_JSDisplayNames::new();
        }
        let fallback_enum = Maybe_Fallback::FromJust(&raw const maybe_fallback);
        let mut language_display_enum: JSDisplayNames_LanguageDisplay = js_display_names_language_display::kDialect;
        // 24. Let languageDisplay be ? GetOption(options, "languageDisplay",
        // "string", « "dialect", "standard" », "dialect").
        let maybe_language_display = GetStringOption_LanguageDisplay(
            isolate,
            options,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::languageDisplay_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            service,
            span_const_string_view::new_string_view_2(&to_array_const_string_view_2(&[
                string_view { __data_: c"dialect".as_ptr(), __size_: 7 },
                string_view { __data_: c"standard".as_ptr(), __size_: 8 },
            ])),
            span_const_LanguageDisplay::new_LanguageDisplay_2(&array_LanguageDisplay_2 {
                __elems_: [js_display_names_language_display::kDialect, js_display_names_language_display::kStandard],
            }),
            optional_LanguageDisplay::new_LanguageDisplay_0(js_display_names_language_display::kDialect),
        );
        if maybe_language_display.IsEmpty() {
            return MaybeDirectHandle_JSDisplayNames::new();
        }
        // 25. If type is "language", then
        if type_enum == type_::kLanguage {
            // a. Set displayNames.[[LanguageDisplay]] to languageDisplay.
            language_display_enum = Maybe_LanguageDisplay::FromJust(&raw const maybe_language_display);
        }
        let mut internal = shared_ptr_DisplayNamesInternal::new_DisplayNamesInternal_0(CreateInternal(
            icu_locale,
            style_enum,
            type_enum,
            fallback_enum == js_display_names_fallback::kCode,
            language_display_enum == js_display_names_language_display::kDialect,
        ));
        let _internal = rt::guard(&raw mut internal);
        if op_eq_DisplayNamesInternal(internal, std::ptr::null_mut::<rt::c_void>()) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___3), message_template::kIcuError)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_JSDisplayNames::new_NullMaybeType(kNullMaybe);
        }
        let managed_internal = DirectHandle_985a::new_9b20(CppGCManaged_DisplayNamesInternal::Create(
            isolate,
            0,
            shared_ptr_DisplayNamesInternal::__Cr_new_shared_ptr_DisplayNamesInternal_ref_e41b3(&raw mut internal),
            allocation_type::kYoung,
        ));
        let display_names = DirectHandle_JSDisplayNames::new_JSDisplayNames(Cast_JSDisplayNames_JSObject_Handle(
            Factory::NewFastOrSlowJSObjectFromMap(factory, map),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::set_flags(display_names.op_arrow().op_arrow().op_arrow(), JSDisplayNames_Flags::new(0));
        Self::set_style(display_names.op_arrow().op_arrow().op_arrow(), style_enum);
        Self::set_fallback(display_names.op_arrow().op_arrow().op_arrow(), fallback_enum);
        Self::set_language_display(display_names.op_arrow().op_arrow().op_arrow(), language_display_enum);
        Self::set_internal(
            display_names.op_arrow().op_arrow().op_arrow(),
            managed_internal.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // Return displayNames.
        MaybeDirectHandle_JSDisplayNames::new_JSDisplayNames(display_names)
    }

    // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn ResolvedOptions(
        isolate: *mut Isolate,
        display_names: DirectHandle_JSDisplayNames,
    ) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut internal = CppGCManaged_DisplayNamesInternal::ptr(
            Self::internal(display_names.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        let mut maybe_locale = rt::room!(Maybe_string);
        {
            rt::large_temp!(t_1, Locale);
            let this_2 =
                CppGCManaged_DisplayNamesInternal_Ptr::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(this_2 as *const *const DisplayNamesInternal_vtable)).locale)(t_1.p(), this_2);
            Intl::ToLanguageTag(&raw mut maybe_locale, t_1.live());
        }
        let _maybe_locale = rt::guard(&raw mut maybe_locale);
        let locale: DirectHandle_String_ = {
            rt::temp!(t_3, string);
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string::c_str({
                    Maybe_string::FromJust_const(t_3.p(), &raw const maybe_locale);
                    t_3.live()
                }),
                allocation_type::kYoung,
            ))
        };
        let style = DirectHandle_String_::new_String_(Self::StyleAsString(
            display_names.op_arrow().op_arrow().op_arrow(),
            isolate,
        ));
        let this_4 = CppGCManaged_DisplayNamesInternal_Ptr::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
        let type_ = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            ((**(this_4 as *const *const DisplayNamesInternal_vtable)).type_)(this_4),
            allocation_type::kYoung,
        ));
        let fallback = DirectHandle_String_::new_String_(Self::FallbackAsString(
            display_names.op_arrow().op_arrow().op_arrow(),
            isolate,
        ));
        let language_display = Self::LanguageDisplayAsString(display_names.op_arrow().op_arrow().op_arrow(), isolate);
        let maybe_create_locale = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::locale_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(locale),
            Just_ShouldThrow_148(kDontThrow),
        );
        let maybe_create_style = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::style_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(style),
            Just_ShouldThrow_148(kDontThrow),
        );
        let maybe_create_type = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::type_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(type_),
            Just_ShouldThrow_148(kDontThrow),
        );
        let maybe_create_fallback = JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::fallback_string(
                factory as *mut FactoryBase_Factory,
            )),
            DirectHandle_Object::new_String__DirectHandle_String_(fallback),
            Just_ShouldThrow_148(kDontThrow),
        );
        if strcmp(c"language".as_ptr(), {
            let this_5 =
                CppGCManaged_DisplayNamesInternal_Ptr::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(this_5 as *const *const DisplayNamesInternal_vtable)).type_)(this_5)
        }) == 0
        {
            let maybe_create_language_display =
                JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                    isolate,
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(options),
                    DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::languageDisplay_string(
                        factory as *mut FactoryBase_Factory,
                    )),
                    DirectHandle_Object::new_String__DirectHandle_String_(language_display),
                    Just_ShouldThrow_148(kDontThrow),
                );
        }
        options
    }

    // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn Of(
        isolate: *mut Isolate,
        display_names: DirectHandle_JSDisplayNames,
        code_obj: Handle_Object,
    ) -> MaybeDirectHandle_Object {
        let mut code = DirectHandle_String_::new();
        if !Object::ToString_Object_Handle(isolate, code_obj).To_String__DirectHandle_String__ptr(&raw mut code) {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let mut internal = CppGCManaged_DisplayNamesInternal::ptr(
            Self::internal(display_names.op_arrow().op_arrow().op_arrow()).op_arrow(),
        );
        let _internal = rt::guard(&raw mut internal);
        rt::large!(maybe_result, Maybe_UnicodeString);
        let this_1 = CppGCManaged_DisplayNamesInternal_Ptr::op_arrow(&raw mut internal) as *const DisplayNamesInternal;
        ((**(this_1 as *const *const DisplayNamesInternal_vtable)).of)(
            maybe_result,
            this_1,
            isolate,
            rt::scoped(String_::ToCString(code.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>()))
                .0
                .get(),
        );
        let _maybe_result = rt::guard(maybe_result);
        if Maybe_UnicodeString::IsEmpty(maybe_result) {
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(DirectHandle_Object::new());
        }
        rt::large!(result, UnicodeString);
        Maybe_UnicodeString::FromJust(result, maybe_result);
        let _result = rt::guard(result);
        if UnicodeString::isBogus(result) != 0 {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        MaybeDirectHandle_Object::new_String_(Intl::ToString(isolate, result).ToHandleChecked())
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
        internal_Intl_AvailableLocales_CheckCalendar_49476::Get(LazyInstanceImpl_5e58::Pointer(
            JSDisplayNames_GetAvailableLocales_available_locales.p(),
        ))
    }
}

pub static JSDisplayNames_GetAvailableLocales_available_locales: rt::Global<LazyInstanceImpl_5e58> =
    rt::Global::zeroed();

impl JSDisplayNames {
    pub unsafe fn StyleAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::style(this) {
            js_display_names_style::kLong => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::long_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_display_names_style::kShort => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::short_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            js_display_names_style::kNarrow => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::narrow_string(Isolate::factory(
                    isolate,
                )
                    as *mut FactoryBase_Factory));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn FallbackAsString(this: *const Self, isolate: *mut Isolate) -> Handle_String_ {
        match Self::fallback(this) {
            js_display_names_fallback::kCode => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::code_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_display_names_fallback::kNone => {
                return Handle_String_::new_InternalizedString(FactoryBase_Factory::none_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LanguageDisplayAsString(this: *const Self, isolate: *mut Isolate) -> DirectHandle_String_ {
        match Self::language_display(this) {
            js_display_names_language_display::kDialect => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::dialect_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            js_display_names_language_display::kStandard => {
                return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::standard_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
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
    pub internal_: TaggedMember_c12d,
    pub flags_: internal_SmiBitFieldMember_Flags_03d63,
}

// Style: identifying the display names style used.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
pub type JSDisplayNames_Style = i32;
pub mod js_display_names_style {
    pub const kLong: i32 = 0;
    pub const kShort: i32 = 1;
    pub const kNarrow: i32 = 2;
}

// Type: identifying the fallback of the display names.
//
// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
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
    pub base: internal_BitFieldGroup_Flags_u32_9d481,
}

impl JSDisplayNames_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_9d481::new(p1) } }

    #[inline]
    pub unsafe fn style(self) -> JSDisplayNames_Style { self.base.get_BitField_Style_0_2() }

    #[inline]
    pub unsafe fn with_style(self, value: JSDisplayNames_Style) -> Self { self.base.with_BitField_Style_0_2(value) }

    #[inline]
    pub unsafe fn fallback(self) -> JSDisplayNames_Fallback { self.base.get_BitField_Fallback_2_1() }

    #[inline]
    pub unsafe fn with_fallback(self, value: JSDisplayNames_Fallback) -> Self {
        self.base.with_BitField_Fallback_2_1(value)
    }

    #[inline]
    pub unsafe fn language_display(self) -> JSDisplayNames_LanguageDisplay {
        self.base.get_BitField_LanguageDisplay_3_1()
    }

    #[inline]
    pub unsafe fn with_language_display(self, value: JSDisplayNames_LanguageDisplay) -> Self {
        self.base.with_BitField_LanguageDisplay_3_1(value)
    }
}

impl JSDisplayNames {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

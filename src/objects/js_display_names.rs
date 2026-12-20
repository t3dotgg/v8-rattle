// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-display-names-inl.h, src/objects/js-display-names.cc, src/objects/js-display-names.h

use crate::imports::{
    build, canonicalize, construct_2, construct_copy, construct_from_str, construct_with_language, construct_with_src,
    create_instance_3, create_instance_u_display_context, destroy_10, for_language_tag, get_base_name,
    get_field_display_name, set_region, set_script, set_to_bogus, strcmp,
};
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move, just_move_unicode_string, just_unicode_string};
use crate::lib::array::{array, to_array_2, to_array_3, to_array_6};
use crate::lib::memory::{
    UniquePtrDateTimePatternGenerator, UniquePtrDisplayNamesInternal, UniquePtrLocaleDisplayNames, allocator, eq_x,
    shared_ptr, shared_ptr_shared_ptr_default_delete,
};
use crate::lib::optional::optional;
use crate::lib::set::SetStringString;
use crate::lib::span::{SpanStringViewBasicStringViewConst, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
use crate::lib::third_party::icu::source::common::unicode::locdspnm::{LocaleDisplayNames, LocaleDisplayNamesVtable};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{
    UDISPCTX_CAPITALIZATION_NONE, UDISPCTX_DIALECT_NAMES, UDISPCTX_LENGTH_FULL, UDISPCTX_LENGTH_SHORT,
    UDISPCTX_NO_SUBSTITUTE, UDISPCTX_STANDARD_NAMES, UDISPCTX_SUBSTITUTE, UDisplayContext,
};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{
    UDATPG_ABBREVIATED, UDATPG_DAYPERIOD_FIELD, UDATPG_DAY_FIELD, UDATPG_ERA_FIELD, UDATPG_FIELD_COUNT,
    UDATPG_HOUR_FIELD, UDATPG_MINUTE_FIELD, UDATPG_MONTH_FIELD, UDATPG_NARROW, UDATPG_QUARTER_FIELD,
    UDATPG_SECOND_FIELD, UDATPG_WEEKDAY_FIELD, UDATPG_WEEK_OF_YEAR_FIELD, UDATPG_WIDE, UDATPG_YEAR_FIELD,
    UDATPG_ZONE_FIELD, UDateTimePGDisplayWidth, UDateTimePatternField,
};
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::bit_field::BitFieldJSDisplayNamesStyle;
use crate::src::base::lazy_instance::LazyInstanceImplCheckCalendar_2;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{AvailableLocales, Intl, Key, MatcherOption, Path, ResolvedLocale};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{
    get_options_object, get_string_option_string_view_js_display_names_fallback,
    get_string_option_string_view_js_display_names_style, get_string_option_string_view_language_display,
    get_string_option_string_view_type,
};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisplayNames {
    pub base: JSObject,
    pub internal: TaggedMember<CppGCManaged<DisplayNamesInternal>>,
    pub flags: SmiBitFieldMember<JSDisplayNamesFlags>,
}

/// Style: identifying the display names style used.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDisplayNamesStyle {
    /// Everything spelled out.
    Long,
    /// Abbreviations used when possible.
    Short,
    /// Use the shortest possible form.
    Narrow,
}

/// Type: identifying the fallback of the display names.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSDisplayNamesFallback {
    Code,
    None,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LanguageDisplay {
    Dialect,
    Standard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisplayNamesFlags {
    pub base: BitFieldGroup<JSDisplayNamesFlags, u32>,
}

impl JSDisplayNamesFlags {
    #[inline]
    pub unsafe fn style(self) -> JSDisplayNamesStyle { self.base.get::<JSDisplayNamesStyle, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_style(self, value: JSDisplayNamesStyle) -> Self {
        self.base.with::<JSDisplayNamesStyle, 0, 2, { BitFieldJSDisplayNamesStyle::MASK_JS_DISPLAY_NAMES_STYLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn fallback(self) -> JSDisplayNamesFallback {
        self.base.get::<JSDisplayNamesFallback, 2, 1, 0, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_fallback(self, value: JSDisplayNamesFallback) -> Self {
        self.base.with_js_display_names_fallback(value)
    }

    #[inline]
    pub unsafe fn language_display(self) -> LanguageDisplay { self.base.get::<LanguageDisplay, 3, 1, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_language_display(self, value: LanguageDisplay) -> Self { self.base.with_language_display(value) }
}

impl JSDisplayNamesStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn style(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDisplayNamesFallback {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn fallback(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LanguageDisplay {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn language_display(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDisplayNamesFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl New<u32> for JSDisplayNamesFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { JSDisplayNamesFlags::new(p1) }
}

impl JSDisplayNames {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged<CppGCManaged<DisplayNamesInternal>> {
        cast::<
            Tagged<CppGCManaged<DisplayNamesInternal>>,
            Tagged<CppGCManaged<DisplayNamesInternal>>,
            CppGCManaged<DisplayNamesInternal>,
            CppGCManaged<DisplayNamesInternal>,
        >((*this).internal.load())
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: Tagged<CppGCManaged<DisplayNamesInternal>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<DisplayNamesInternal>>>::store(
            &raw mut (*this).internal,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> JSDisplayNamesFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: JSDisplayNamesFlags) {
        SmiBitFieldMember::<JSDisplayNamesFlags>::store(&raw mut (*this).flags, value);
    }

    #[inline]
    pub unsafe fn set_style(this: *mut Self, style: JSDisplayNamesStyle) {
        Self::set_flags(this, Self::flags(this).with_style(style));
    }

    #[inline]
    pub unsafe fn style(this: *const Self) -> JSDisplayNamesStyle { Self::flags(this).style() }

    #[inline]
    pub unsafe fn set_fallback(this: *mut Self, fallback: JSDisplayNamesFallback) {
        Self::set_flags(this, Self::flags(this).with_fallback(fallback));
    }

    #[inline]
    pub unsafe fn fallback(this: *const Self) -> JSDisplayNamesFallback { Self::flags(this).fallback() }

    #[inline]
    pub unsafe fn set_language_display(this: *mut Self, language_display: LanguageDisplay) {
        Self::set_flags(this, Self::flags(this).with_language_display(language_display));
    }

    #[inline]
    pub unsafe fn language_display(this: *const Self) -> LanguageDisplay { Self::flags(this).language_display() }
}

/// Type: identifying the types of the display names.
///
/// https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Undefined,
    Language,
    Region,
    Script,
    Currency,
    Calendar,
    DateTimeField,
}

pub unsafe fn is_unicode_script_subtag(value: *const basic_string<i8>) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::object!(LocaleBuilder, builder = construct_2());
    {
        rt::temp!(t, Locale);
        build(t.p(), set_script(builder, StringPiece::from_string(value)), &raw mut status);
        t.live();
    }
    u_success(status) != 0
}

pub unsafe fn is_unicode_region_subtag(value: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::empty(value) {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::object!(LocaleBuilder, builder = construct_2());
    {
        rt::temp!(t, Locale);
        build(t.p(), set_region(builder, StringPiece::from_string(value)), &raw mut status);
        t.live();
    }
    u_success(status) != 0
}

pub unsafe fn to_u_display_context(style: JSDisplayNamesStyle) -> UDisplayContext {
    match style {
        JSDisplayNamesStyle::Long => UDISPCTX_LENGTH_FULL,
        JSDisplayNamesStyle::Short | JSDisplayNamesStyle::Narrow => UDISPCTX_LENGTH_SHORT,
    }
}

/// Abstract class for all different types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayNamesInternal {
    pub vptr: *const rt::Table,
}

impl DisplayNamesInternal {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::DisplayNamesInternal;

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const DISPLAY_NAMES_INTERNAL_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayNamesInternalVtable {
    pub destroy: unsafe fn(*mut DisplayNamesInternal),
    pub delete: unsafe fn(*mut DisplayNamesInternal),
    pub type_: unsafe fn(*const DisplayNamesInternal) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const DisplayNamesInternal),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const DisplayNamesInternal, *mut Isolate, *const i8),
}

pub static DISPLAY_NAMES_INTERNAL_VTABLE: rt::Const<(rt::VTable<DisplayNamesInternalVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DisplayNamesInternalVtable {
            destroy: DisplayNamesInternal::destroy,
            delete: |p0| unsafe {
                DisplayNamesInternal::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: |p0| rt::pure_virtual(),
            locale: |p0, p1| rt::pure_virtual(),
            of: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNamesCommon {
    pub base: DisplayNamesInternal,
    pub ldn: UniquePtrLocaleDisplayNames,
    pub style: JSDisplayNamesStyle,
}

impl LocaleDisplayNamesCommon {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: DisplayNamesInternal::new(), ldn: UniquePtrLocaleDisplayNames::new(), style };
        this.base.vptr = &raw const LOCALE_DISPLAY_NAMES_COMMON_VTABLE.0.0.slots as *const rt::Table;
        let sub: UDisplayContext = if fallback { UDISPCTX_SUBSTITUTE } else { UDISPCTX_NO_SUBSTITUTE };
        let dialect_context: UDisplayContext = if dialect { UDISPCTX_DIALECT_NAMES } else { UDISPCTX_STANDARD_NAMES };
        let mut display_context: [UDisplayContext; 4] =
            [to_u_display_context(this.style), dialect_context, UDISPCTX_CAPITALIZATION_NONE, sub];
        UniquePtrLocaleDisplayNames::reset_locale_display_names(
            &raw mut this.ldn,
            create_instance_u_display_context(locale, &raw mut display_context as *mut UDisplayContext, 4),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const LOCALE_DISPLAY_NAMES_COMMON_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrLocaleDisplayNames::destroy::<(), (), ()>(&raw mut (*this).ldn);
        DisplayNamesInternal::destroy(this as *mut DisplayNamesInternal);
    }

    #[inline]
    pub unsafe fn locale(ret: *mut Locale, this: *const Self) {
        let object = (*this).ldn.arrow() as *const LocaleDisplayNames;
        construct_copy(ret, ((**(object as *const *const LocaleDisplayNamesVtable)).get_locale)(object));
    }

    #[inline]
    pub unsafe fn locale_display_names(this: *const Self) -> *mut LocaleDisplayNames { (*this).ldn.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleDisplayNamesCommonVtable {
    pub destroy: unsafe fn(*mut LocaleDisplayNamesCommon),
    pub delete: unsafe fn(*mut LocaleDisplayNamesCommon),
    pub type_: unsafe fn(*const LocaleDisplayNamesCommon) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const LocaleDisplayNamesCommon),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const LocaleDisplayNamesCommon, *mut Isolate, *const i8),
}

pub static LOCALE_DISPLAY_NAMES_COMMON_VTABLE: rt::Const<(rt::VTable<LocaleDisplayNamesCommonVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocaleDisplayNamesCommonVtable {
            destroy: LocaleDisplayNamesCommon::destroy,
            delete: |p0| unsafe {
                LocaleDisplayNamesCommon::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: |p0| rt::pure_virtual(),
            locale: LocaleDisplayNamesCommon::locale,
            of: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageNames {
    pub base: LocaleDisplayNamesCommon,
}

impl LanguageNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const LANGUAGE_NAMES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocaleDisplayNamesCommon::destroy(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"language".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let mut status = U_ZERO_ERROR;
        // 1.a If code does not match the unicode_language_id production, throw a
        // range_error exception.
        rt::object!(
            Locale,
            tag_locale = for_language_tag(
                {
                    rt::local!(StringPiece, v = construct_from_str(code));
                    *v
                },
                &raw mut status
            )
        );
        rt::object!(
            Locale,
            l = construct_with_language(
                get_base_name(tag_locale),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>()
            )
        );
        if u_failure(status) != 0
            || Locale::ne(tag_locale, l)
            || !JSLocale::starts_with_unicode_language_id(basic_string_view::<i8, CharTraitsI8>::from_s(code))
        {
            throw_new_error!(isolate, ret);
        }
        // 1.b If is_structurally_valid_language_tag(code) is false, throw a range_error
        // exception.

        // 1.c Set code to CanonicalizeUnicodeLocaleId(code).
        canonicalize(l, &raw mut status);
        let mut checked = rt::room!(basic_string<i8>);
        Locale::to_language_tag(&raw mut checked, l, &raw mut status);
        let _checked = rt::guard(&raw mut checked);
        if u_failure(status) != 0 {
            throw_new_error!(isolate, ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(object as *const *const LocaleDisplayNamesVtable)).locale_display_name_2)(
            object,
            <basic_string<i8>>::c_str(&raw const checked),
            result,
        );
        just_unicode_string(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageNamesVtable {
    pub destroy: unsafe fn(*mut LanguageNames),
    pub delete: unsafe fn(*mut LanguageNames),
    pub type_: unsafe fn(*const LanguageNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const LanguageNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const LanguageNames, *mut Isolate, *const i8),
}

pub static LANGUAGE_NAMES_VTABLE: rt::Const<(rt::VTable<LanguageNamesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageNamesVtable {
        destroy: LanguageNames::destroy,
        delete: |p0| unsafe {
            LanguageNames::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: LanguageNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: LanguageNames::of,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionNames {
    pub base: LocaleDisplayNamesCommon,
}

impl RegionNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const REGION_NAMES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocaleDisplayNamesCommon::destroy(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"region".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::object!(
            basic_string<i8>,
            code_str = <basic_string<i8>>::construct_with_s(code, rt::zeroed!(allocator<i8>))
        );
        if !is_unicode_region_subtag(code_str) {
            throw_new_error!(isolate, ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(object as *const *const LocaleDisplayNamesVtable)).region_display_name)(
            object,
            <basic_string<i8>>::c_str(code_str),
            result,
        );
        just_unicode_string(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionNamesVtable {
    pub destroy: unsafe fn(*mut RegionNames),
    pub delete: unsafe fn(*mut RegionNames),
    pub type_: unsafe fn(*const RegionNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const RegionNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const RegionNames, *mut Isolate, *const i8),
}

pub static REGION_NAMES_VTABLE: rt::Const<(rt::VTable<RegionNamesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegionNamesVtable {
        destroy: RegionNames::destroy,
        delete: |p0| unsafe {
            RegionNames::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: RegionNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: RegionNames::of,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptNames {
    pub base: LocaleDisplayNamesCommon,
}

impl ScriptNames {
    #[inline]
    pub unsafe fn new(locale: *const Locale, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.base.base.vptr = &raw const SCRIPT_NAMES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocaleDisplayNamesCommon::destroy(this as *mut LocaleDisplayNamesCommon); }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"script".as_ptr() }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::object!(
            basic_string<i8>,
            code_str = <basic_string<i8>>::construct_with_s(code, rt::zeroed!(allocator<i8>))
        );
        if !is_unicode_script_subtag(code_str) {
            throw_new_error!(isolate, ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(object as *const *const LocaleDisplayNamesVtable)).script_display_name)(
            object,
            <basic_string<i8>>::c_str(code_str),
            result,
        );
        just_unicode_string(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptNamesVtable {
    pub destroy: unsafe fn(*mut ScriptNames),
    pub delete: unsafe fn(*mut ScriptNames),
    pub type_: unsafe fn(*const ScriptNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const ScriptNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const ScriptNames, *mut Isolate, *const i8),
}

pub static SCRIPT_NAMES_VTABLE: rt::Const<(rt::VTable<ScriptNamesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptNamesVtable {
        destroy: ScriptNames::destroy,
        delete: |p0| unsafe {
            ScriptNames::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: ScriptNames::type_,
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: ScriptNames::of,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames {
    pub base: LocaleDisplayNamesCommon,
    pub key: basic_string<i8>,
    pub prevent_fallback: bool,
}

impl KeyValueDisplayNames {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNamesStyle,
        fallback: bool,
        dialect: bool,
        key: *const i8,
        prevent_fallback: bool,
    ) {
        *(this as *mut LocaleDisplayNamesCommon) = LocaleDisplayNamesCommon::new(locale, style, fallback, dialect);
        (*this).base.base.vptr = &raw const KEY_VALUE_DISPLAY_NAMES_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_with_s(&raw mut (*this).key, key, rt::zeroed!(allocator<i8>));
        (*this).prevent_fallback = prevent_fallback;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const KEY_VALUE_DISPLAY_NAMES_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).key);
        LocaleDisplayNamesCommon::destroy(this as *mut LocaleDisplayNamesCommon);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).key) }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::object!(
            basic_string<i8>,
            code_str = <basic_string<i8>>::construct_with_s(code, rt::zeroed!(allocator<i8>))
        );
        rt::object!(result = UnicodeString::construct());
        let object = LocaleDisplayNamesCommon::locale_display_names(this as *const LocaleDisplayNamesCommon)
            as *const LocaleDisplayNames;
        ((**(object as *const *const LocaleDisplayNamesVtable)).key_value_display_name)(
            object,
            <basic_string<i8>>::c_str(&raw const (*this).key),
            <basic_string<i8>>::c_str(code_str),
            result,
        );
        // Work around the issue that the keyValueDisplayNames ignore no
        // substitution and always fallback.
        if {
            rt::temp!(t, UnicodeString);
            (*this).prevent_fallback
                && UnicodeString::length(result) == 3
                && <basic_string<i8>>::length(code_str) == 3
                && UnicodeString::eq_unicode_string(result, {
                    construct_with_src(t.p(), <basic_string<i8>>::c_str(code_str), -1, UnicodeString::INVARIANT);
                    t.live()
                })
        } {
            set_to_bogus(result);
        }
        just_unicode_string(ret, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNamesVtable {
    pub destroy: unsafe fn(*mut KeyValueDisplayNames),
    pub delete: unsafe fn(*mut KeyValueDisplayNames),
    pub type_: unsafe fn(*const KeyValueDisplayNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const KeyValueDisplayNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const KeyValueDisplayNames, *mut Isolate, *const i8),
}

pub static KEY_VALUE_DISPLAY_NAMES_VTABLE: rt::Const<(rt::VTable<KeyValueDisplayNamesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: KeyValueDisplayNamesVtable {
            destroy: KeyValueDisplayNames::destroy,
            delete: |p0| unsafe {
                KeyValueDisplayNames::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: KeyValueDisplayNames::type_,
            locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
            of: KeyValueDisplayNames::of,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyNames {
    pub base: KeyValueDisplayNames,
}

impl CurrencyNames {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNamesStyle,
        fallback: bool,
        dialect: bool,
    ) {
        KeyValueDisplayNames::construct(
            this as *mut KeyValueDisplayNames,
            locale,
            style,
            fallback,
            dialect,
            c"currency".as_ptr(),
            fallback == false,
        );
        *(this as *mut *const rt::Table) = &raw const CURRENCY_NAMES_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KeyValueDisplayNames::destroy(this as *mut KeyValueDisplayNames); }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::object!(
            basic_string<i8>,
            code_str = <basic_string<i8>>::construct_with_s(code, rt::zeroed!(allocator<i8>))
        );
        if !Intl::is_well_formed_currency(<basic_string<i8>>::to_string_view(code_str)) {
            throw_new_error!(isolate, ret);
        }
        KeyValueDisplayNames::of(ret, this as *const KeyValueDisplayNames, isolate, code);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyNamesVtable {
    pub destroy: unsafe fn(*mut CurrencyNames),
    pub delete: unsafe fn(*mut CurrencyNames),
    pub type_: unsafe fn(*const CurrencyNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const CurrencyNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const CurrencyNames, *mut Isolate, *const i8),
}

pub static CURRENCY_NAMES_VTABLE: rt::Const<(rt::VTable<CurrencyNamesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CurrencyNamesVtable {
        destroy: CurrencyNames::destroy,
        delete: |p0| unsafe {
            CurrencyNames::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: |p0| unsafe { KeyValueDisplayNames::type_(p0 as *const KeyValueDisplayNames) },
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: CurrencyNames::of,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarNames {
    pub base: KeyValueDisplayNames,
}

impl CalendarNames {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        locale: *const Locale,
        style: JSDisplayNamesStyle,
        fallback: bool,
        dialect: bool,
    ) {
        KeyValueDisplayNames::construct(
            this as *mut KeyValueDisplayNames,
            locale,
            style,
            fallback,
            dialect,
            c"calendar".as_ptr(),
            false,
        );
        *(this as *mut *const rt::Table) = &raw const CALENDAR_NAMES_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { KeyValueDisplayNames::destroy(this as *mut KeyValueDisplayNames); }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        rt::object!(
            basic_string<i8>,
            code_str = <basic_string<i8>>::construct_with_s(code, rt::zeroed!(allocator<i8>))
        );
        if !Intl::is_well_formed_calendar(<basic_string<i8>>::to_string_view(code_str)) {
            throw_new_error!(isolate, ret);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarNamesVtable {
    pub destroy: unsafe fn(*mut CalendarNames),
    pub delete: unsafe fn(*mut CalendarNames),
    pub type_: unsafe fn(*const CalendarNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const CalendarNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const CalendarNames, *mut Isolate, *const i8),
}

pub static CALENDAR_NAMES_VTABLE: rt::Const<(rt::VTable<CalendarNamesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CalendarNamesVtable {
        destroy: CalendarNames::destroy,
        delete: |p0| unsafe {
            CalendarNames::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        type_: |p0| unsafe { KeyValueDisplayNames::type_(p0 as *const KeyValueDisplayNames) },
        locale: |p0, p1| unsafe { LocaleDisplayNamesCommon::locale(p0, p1 as *const LocaleDisplayNamesCommon) },
        of: CalendarNames::of,
    },
},));

pub unsafe fn style_to_u_date_time_pg_display_width(style: JSDisplayNamesStyle) -> UDateTimePGDisplayWidth {
    match style {
        JSDisplayNamesStyle::Long => UDATPG_WIDE,
        JSDisplayNamesStyle::Short => UDATPG_ABBREVIATED,
        JSDisplayNamesStyle::Narrow => UDATPG_NARROW,
    }
}

pub unsafe fn string_to_u_date_time_pattern_field(code: *const i8) -> UDateTimePatternField {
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
    pub locale: Locale,
    pub width: UDateTimePGDisplayWidth,
    pub generator: UniquePtrDateTimePatternGenerator,
}

impl DateTimeFieldNames {
    #[inline]
    pub unsafe fn construct(this: *mut Self, locale: *const Locale, style: JSDisplayNamesStyle, fallback: bool) {
        *(this as *mut DisplayNamesInternal) = DisplayNamesInternal::new();
        (*this).base.vptr = &raw const DATE_TIME_FIELD_NAMES_VTABLE.0.0.slots as *const rt::Table;
        construct_copy(&raw mut (*this).locale, locale);
        (*this).width = style_to_u_date_time_pg_display_width(style);
        (*this).generator = UniquePtrDateTimePatternGenerator::new();
        let mut status = U_ZERO_ERROR;
        UniquePtrDateTimePatternGenerator::reset_date_time_pattern_generator(
            &raw mut (*this).generator,
            create_instance_3(&raw const (*this).locale, &raw mut status),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DATE_TIME_FIELD_NAMES_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrDateTimePatternGenerator::destroy::<(), (), ()>(&raw mut (*this).generator);
        destroy_10(&raw mut (*this).locale);
        DisplayNamesInternal::destroy(this as *mut DisplayNamesInternal);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const i8 { c"dateTimeField".as_ptr() }

    #[inline]
    pub unsafe fn locale(ret: *mut Locale, this: *const Self) { construct_copy(ret, &raw const (*this).locale); }

    #[inline]
    pub unsafe fn of(ret: *mut Maybe<UnicodeString>, this: *const Self, isolate: *mut Isolate, code: *const i8) {
        let field = string_to_u_date_time_pattern_field(code);
        if field == UDATPG_FIELD_COUNT {
            throw_new_error!(isolate, ret);
        }
        {
            rt::temp!(t, UnicodeString);
            get_field_display_name(t.p(), (*this).generator.arrow(), field, (*this).width);
            just_move_unicode_string(ret, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeFieldNamesVtable {
    pub destroy: unsafe fn(*mut DateTimeFieldNames),
    pub delete: unsafe fn(*mut DateTimeFieldNames),
    pub type_: unsafe fn(*const DateTimeFieldNames) -> *const i8,
    pub locale: unsafe fn(*mut Locale, *const DateTimeFieldNames),
    pub of: unsafe fn(*mut Maybe<UnicodeString>, *const DateTimeFieldNames, *mut Isolate, *const i8),
}

pub static DATE_TIME_FIELD_NAMES_VTABLE: rt::Const<(rt::VTable<DateTimeFieldNamesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateTimeFieldNamesVtable {
            destroy: DateTimeFieldNames::destroy,
            delete: |p0| unsafe {
                DateTimeFieldNames::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            type_: DateTimeFieldNames::type_,
            locale: DateTimeFieldNames::locale,
            of: DateTimeFieldNames::of,
        },
    },));

pub unsafe fn create_internal(
    locale: *const Locale,
    style: JSDisplayNamesStyle,
    type_: Type,
    fallback: bool,
    dialect: bool,
) -> *mut DisplayNamesInternal {
    match type_ {
        Type::Language => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<LanguageNames>()) as *mut LanguageNames,
                LanguageNames::new(locale, style, fallback, dialect),
            ))
            .base
            .base
        }
        Type::Region => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<RegionNames>()) as *mut RegionNames,
                RegionNames::new(locale, style, fallback, false),
            ))
            .base
            .base
        }
        Type::Script => {
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<ScriptNames>()) as *mut ScriptNames,
                ScriptNames::new(locale, style, fallback, false),
            ))
            .base
            .base
        }
        Type::Currency => {
            let p = rt::operator_new(size_of::<CurrencyNames>()) as *mut CurrencyNames;
            CurrencyNames::construct(p, locale, style, fallback, false);
            &raw mut (*p).base.base.base
        }
        Type::Calendar => {
            let p = rt::operator_new(size_of::<CalendarNames>()) as *mut CalendarNames;
            CalendarNames::construct(p, locale, style, fallback, false);
            &raw mut (*p).base.base.base
        }
        Type::DateTimeField => {
            let p = rt::operator_new(size_of::<DateTimeFieldNames>()) as *mut DateTimeFieldNames;
            DateTimeFieldNames::construct(p, locale, style, fallback);
            p as *mut DisplayNamesInternal
        }
        _ => unreachable!(),
    }
}

pub trait Make: Sized {
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self>;
}

impl JSDisplayNames {
    /// Creates display names object with properties derived from input
    /// locales and options.
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        let mut options = DirectHandle::<JSReceiver>::new();
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<VectorStringAllocator>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if Maybe::<VectorStringAllocator>::is_empty_2(maybe_requested_locales) {
            return MaybeDirectHandle::<Self>::from_direct_handle(DirectHandle::<Self>::new());
        }
        let mut requested_locales = rt::room!(VectorStringAllocator);
        Maybe::<VectorStringAllocator>::from_just_2(&raw mut requested_locales, maybe_requested_locales);
        let _requested_locales = rt::guard(&raw mut requested_locales);
        // 4. Let options be ? GetOptionsObject(options).
        if !get_options_object(isolate, input_options, service).to(&raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Note: No need to create a record. It's not observable.
        // 5. Let opt be a new Record.

        // 6. Let localeData be %DisplayNames%.[[LocaleData]].

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = Maybe::<MatcherOption>::from_just(&raw const maybe_locale_matcher);
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // «  ».
        // 9. Let r be ResolveLocale(%DisplayNames%.[[AvailableLocales]],
        //     requestedLocales, opt, %DisplayNames%.[[RelevantExtensionKeys]]).
        rt::object!(r = ResolvedLocale::construct());
        if {
            rt::temp!(t, SetStringString);
            rt::temp!(t_2, Maybe<ResolvedLocale>);
            Intl::resolve_locale(
                t_2.p(),
                isolate,
                Self::get_available_locales(),
                &raw const requested_locales,
                matcher,
                {
                    SetStringString::construct(t.p());
                    t.live()
                },
            );
            !Maybe::<ResolvedLocale>::to_ptr(t_2.live(), r)
        } {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::object!(Locale, icu_locale = construct_copy(&raw const (*r).icu_locale));
        // 10. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view_js_display_names_style(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
                *const [basic_string_view<i8, CharTraitsI8>; 3],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"short".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"narrow".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSDisplayNamesStyle, *const JSDisplayNamesStyle>::from_array_arr::<3>(&array::<
                JSDisplayNamesStyle,
                3,
            > {
                __elems: [JSDisplayNamesStyle::Long, JSDisplayNamesStyle::Short, JSDisplayNamesStyle::Narrow],
            }),
            optional::<JSDisplayNamesStyle>::from_v(JSDisplayNamesStyle::Long),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = Maybe::<JSDisplayNamesStyle>::from_just(&raw const maybe_style);
        // 11. Set displayNames.[[Style]] to style.

        // 12. Let type be ? GetOption(options, "type", "string", « "language",
        // "region", "script", "currency" , "calendar", "dateTimeField", "unit"»,
        // undefined).
        let maybe_type = get_string_option_string_view_type(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<6>(&to_array_6::<
                *const [basic_string_view<i8, CharTraitsI8>; 6],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"language".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"region".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"script".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"currency".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"calendar".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dateTimeField".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<Type, *const Type>::from_array_arr::<6>(&array::<Type, 6> {
                __elems: [
                    Type::Language,
                    Type::Region,
                    Type::Script,
                    Type::Currency,
                    Type::Calendar,
                    Type::DateTimeField,
                ],
            }),
            optional::<Type>::from_v(Type::Undefined),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = Maybe::<Type>::from_just(&raw const maybe_type);
        // 13. If type is undefined, throw a TypeError exception.
        if matches!(type_enum, Type::Undefined) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidArgument)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 14. Set displayNames.[[Type]] to type.

        // 15. Let fallback be ? GetOption(options, "fallback", "string",
        //     « "code", "none" », "code").
        let maybe_fallback = get_string_option_string_view_js_display_names_fallback(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::fallback_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"code".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"none".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<JSDisplayNamesFallback, *const JSDisplayNamesFallback>::from_array_arr::<2>(&array::<
                JSDisplayNamesFallback,
                2,
            > {
                __elems: [JSDisplayNamesFallback::Code, JSDisplayNamesFallback::None],
            }),
            optional::<JSDisplayNamesFallback>::from_v(JSDisplayNamesFallback::Code),
        );
        maybe_return!(maybe_fallback, MaybeDirectHandle::<Self>::new());
        let fallback_enum = Maybe::<JSDisplayNamesFallback>::from_just(&raw const maybe_fallback);
        // 16. Set displayNames.[[Fallback]] to fallback.

        let mut language_display_enum = LanguageDisplay::Dialect;
        // 24. Let languageDisplay be ? GetOption(options, "languageDisplay",
        // "string", « "dialect", "standard" », "dialect").
        let maybe_language_display = get_string_option_string_view_language_display(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::language_display_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            service,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dialect".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"standard".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<LanguageDisplay, *const LanguageDisplay>::from_array_arr::<2>(&array::<LanguageDisplay, 2> {
                __elems: [LanguageDisplay::Dialect, LanguageDisplay::Standard],
            }),
            optional::<LanguageDisplay>::from_v(LanguageDisplay::Dialect),
        );
        maybe_return!(maybe_language_display, MaybeDirectHandle::<Self>::new());
        // 25. If type is "language", then
        if matches!(type_enum, Type::Language) {
            // a. Set displayNames.[[LanguageDisplay]] to languageDisplay.
            language_display_enum = Maybe::<LanguageDisplay>::from_just(&raw const maybe_language_display);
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

        rt::scoped!(
            shared_ptr<DisplayNamesInternal>,
            internal = <shared_ptr<DisplayNamesInternal>>::with_p::<
                UniquePtrDisplayNamesInternal,
                DisplayNamesInternal,
                shared_ptr_shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
            >(create_internal(
                icu_locale,
                style_enum,
                type_enum,
                matches!(fallback_enum, JSDisplayNamesFallback::Code),
                matches!(language_display_enum, LanguageDisplay::Dialect)
            ))
        );
        if eq_x::<DisplayNamesInternal>(internal, std::ptr::null_mut::<rt::c_void>()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::IcuError).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let managed_internal = DirectHandle::<CppGCManaged<DisplayNamesInternal>>::from_handle(CppGCManaged::<
            DisplayNamesInternal,
        >::create(
            isolate,
            0,
            <shared_ptr<DisplayNamesInternal>>::new_move(&raw mut internal),
            AllocationType::Young,
        ));
        let display_names = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_fast_or_slow_js_object_from_map(factory, map),
        ));
        Self::set_flags(display_names.arrow().arrow().arrow(), JSDisplayNamesFlags::new(0));
        Self::set_style(display_names.arrow().arrow().arrow(), style_enum);
        Self::set_fallback(display_names.arrow().arrow().arrow(), fallback_enum);
        Self::set_language_display(display_names.arrow().arrow().arrow(), language_display_enum);
        Self::set_internal(
            display_names.arrow().arrow().arrow(),
            managed_internal.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Return displayNames.
        MaybeDirectHandle::from_direct_handle(display_names)
    }
}

impl Make for JSDisplayNames {
    #[inline(always)]
    unsafe fn make(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object>,
        input_options: DirectHandle<Object>,
        service: *const i8,
    ) -> MaybeDirectHandle<JSDisplayNames> {
        JSDisplayNames::make(isolate, map, locales, input_options, service)
    }
}

impl JSDisplayNames {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn resolved_options(isolate: *mut Isolate, display_names: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::scoped!(
            CppGCManagedPtr<DisplayNamesInternal>,
            internal = CppGCManaged::<DisplayNamesInternal>::ptr::<
                { TypeIdForManaged::<DisplayNamesInternal>::VALUE as u32 },
            >(Self::internal(display_names.arrow().arrow().arrow()).arrow())
        );
        rt::local!(maybe_locale, Maybe<basic_string<i8>>);
        {
            rt::temp!(t, Locale);
            let object =
                CppGCManagedPtr::<DisplayNamesInternal>::arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(object as *const *const DisplayNamesInternalVtable)).locale)(t.p(), object);
            Intl::to_language_tag(maybe_locale, t.live());
        }
        let _maybe_locale = rt::guard(maybe_locale);
        let locale: DirectHandle<String> = {
            rt::temp!(t, basic_string<i8>);
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str({
                    Maybe::<basic_string<i8>>::from_just_2(t.p(), maybe_locale);
                    t.live()
                }),
                AllocationType::Young,
            ))
        };
        let style =
            DirectHandle::<String>::from_handle(Self::style_as_string(display_names.arrow().arrow().arrow(), isolate));
        let object = CppGCManagedPtr::<DisplayNamesInternal>::arrow(&raw mut internal) as *const DisplayNamesInternal;
        let type_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            ((**(object as *const *const DisplayNamesInternalVtable)).type_)(object),
            AllocationType::Young,
        ));
        let fallback = DirectHandle::<String>::from_handle(Self::fallback_as_string(
            display_names.arrow().arrow().arrow(),
            isolate,
        ));
        let language_display = Self::language_display_as_string(display_names.arrow().arrow().arrow(), isolate);
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::locale_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(locale),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::style_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(style),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::type_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(type_),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::fallback_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_direct_handle(fallback),
            just_move::<ShouldThrow>(ShouldThrow::DontThrow),
        );
        if strcmp(c"language".as_ptr(), {
            let object_2 =
                CppGCManagedPtr::<DisplayNamesInternal>::arrow(&raw mut internal) as *const DisplayNamesInternal;
            ((**(object_2 as *const *const DisplayNamesInternalVtable)).type_)(object_2)
        }) == 0
        {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(options),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::language_display_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_direct_handle(language_display),
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            );
        }
        options
    }

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn of(
        isolate: *mut Isolate,
        display_names: DirectHandle<Self>,
        code_obj: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut code = DirectHandle::<String>::new();
        assign_return_on_exception!(&raw mut code, Object::to_string_object_handle(isolate, code_obj));
        rt::scoped!(
            CppGCManagedPtr<DisplayNamesInternal>,
            internal = CppGCManaged::<DisplayNamesInternal>::ptr::<
                { TypeIdForManaged::<DisplayNamesInternal>::VALUE as u32 },
            >(Self::internal(display_names.arrow().arrow().arrow()).arrow())
        );
        rt::local!(maybe_result, Maybe<UnicodeString>);
        let object = CppGCManagedPtr::<DisplayNamesInternal>::arrow(&raw mut internal) as *const DisplayNamesInternal;
        ((**(object as *const *const DisplayNamesInternalVtable)).of)(
            maybe_result,
            object,
            isolate,
            rt::scoped(String::to_c_string(code.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get(),
        );
        let _maybe_result = rt::guard(maybe_result);
        if Maybe::<UnicodeString>::is_empty_2(maybe_result) {
            return MaybeDirectHandle::<Object>::from_direct_handle(DirectHandle::<Object>::new());
        }
        rt::object!(UnicodeString, result = Maybe::<UnicodeString>::from_just_unicode_string(maybe_result));
        if UnicodeString::is_bogus(result) != 0 {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        MaybeDirectHandle::from_handle::<String>(Intl::to_string(isolate, result).to_handle_checked())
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

impl Key for CheckCalendar {
    #[inline(always)]
    unsafe fn key() -> *const i8 { CheckCalendar::key() }
}

impl Path for CheckCalendar {
    #[inline(always)]
    unsafe fn path() -> *const i8 { CheckCalendar::path() }
}

impl JSDisplayNames {
    pub unsafe fn get_available_locales() -> *const SetStringString {
        AvailableLocales::<CheckCalendar>::get(LazyInstanceImplCheckCalendar_2::pointer::<24>(AVAILABLE_LOCALES.p()))
    }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckCalendar_2> = rt::Global::zeroed();

impl JSDisplayNames {
    pub unsafe fn style_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::style(this) {
            JSDisplayNamesStyle::Long => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::long_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            JSDisplayNamesStyle::Short => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::short_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            JSDisplayNamesStyle::Narrow => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::narrow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
        }
    }

    pub unsafe fn fallback_as_string(this: *const Self, isolate: *mut Isolate) -> Handle<String> {
        match Self::fallback(this) {
            JSDisplayNamesFallback::Code => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::code_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
            JSDisplayNamesFallback::None => Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<Factory>::none_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            ),
        }
    }

    pub unsafe fn language_display_as_string(this: *const Self, isolate: *mut Isolate) -> DirectHandle<String> {
        match Self::language_display(this) {
            LanguageDisplay::Dialect => DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::dialect_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            LanguageDisplay::Standard => {
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::standard_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ))
            }
        }
    }
}

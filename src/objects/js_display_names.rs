// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-display-names-inl.h, src/objects/js-display-names.cc, src/objects/js-display-names.h

use std::ptr;
use crate::imports::{
    build_mut, canonicalize, construct_2, construct_copy, construct_from_str, construct_with_language,
    construct_with_src, create_instance_3, create_instance_u_display_context, dispose_9, for_language_tag,
    get_base_name, get_field_display_name, set_region, set_script, set_to_bogus, strcmp,
};
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_3, just_copy_2};
use crate::lib::array::{array, to_array_2, to_array_3, to_array_6};
use crate::lib::memory::{
    allocator, default_delete, eq_value_ptrrtcvoid, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::set::SetStringString;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{
    UDATPG_ABBREVIATED, UDATPG_DAYPERIOD_FIELD, UDATPG_DAY_FIELD, UDATPG_ERA_FIELD, UDATPG_FIELD_COUNT,
    UDATPG_HOUR_FIELD, UDATPG_MINUTE_FIELD, UDATPG_MONTH_FIELD, UDATPG_NARROW, UDATPG_QUARTER_FIELD,
    UDATPG_SECOND_FIELD, UDATPG_WEEKDAY_FIELD, UDATPG_WEEK_OF_YEAR_FIELD, UDATPG_WIDE, UDATPG_YEAR_FIELD,
    UDATPG_ZONE_FIELD, UDateTimePGDisplayWidth, UDateTimePatternField,
};
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitField;
use crate::src::base::lazy_instance::LazyInstanceImplCheckCalendar_2;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_intl::Make;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::intl_objects::{Intl, Key, Path, ResolvedLocale};
use crate::src::objects::js_locale::JSLocale;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::option_utils::{get_options_object, get_string_option_string_view};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDisplayNames {
    pub base: JSObject,
    pub internal: TaggedMember<CppGCManaged<DisplayNamesInternal>>,
    pub flags: SmiBitFieldMember<JSDisplayNamesFlags>,
}

rt::derives!(JSDisplayNames, base: JSObject);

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

rt::derives!(JSDisplayNamesFlags, base: BitFieldGroup<JSDisplayNamesFlags, u32>);

impl JSDisplayNamesFlags {
    #[inline]
    pub unsafe fn style(self) -> JSDisplayNamesStyle { self.get::<JSDisplayNamesStyle, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_style(self, value: JSDisplayNamesStyle) -> Self {
        self.with::<JSDisplayNamesStyle, 0, 2, { <BitField<JSDisplayNamesStyle, 0, 2>>::MASK_JS_DISPLAY_NAMES_STYLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn fallback(self) -> JSDisplayNamesFallback { self.get::<JSDisplayNamesFallback, 2, 1, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_fallback(self, value: JSDisplayNamesFallback) -> Self {
        self.with::<JSDisplayNamesFallback, 2, 1, { <BitField<JSDisplayNamesFallback, 2, 1>>::MASK_JS_DISPLAY_NAMES_FALLBACK }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn language_display(self) -> LanguageDisplay { self.get::<LanguageDisplay, 3, 1, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_language_display(self, value: LanguageDisplay) -> Self {
        self.with::<LanguageDisplay, 3, 1, { <BitField<LanguageDisplay, 3, 1>>::MASK_LANGUAGE_DISPLAY }, 0, 0, 0, 0>(
            value,
        )
    }
}

impl JSDisplayNamesStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Long as i32 || number > Self::Narrow as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDisplayNamesFallback {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Code as i32 || number > Self::None as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LanguageDisplay {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Dialect as i32 || number > Self::Standard as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDisplayNamesFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSDisplayNamesFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSDisplayNames {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn internal(&self) -> Tagged<CppGCManaged<DisplayNamesInternal>> {
        cast::<CppGCManaged<DisplayNamesInternal>, CppGCManaged<DisplayNamesInternal>, _, _>(self.internal.load())
    }

    #[inline]
    pub unsafe fn set_internal(&self, value: Tagged<CppGCManaged<DisplayNamesInternal>>, mode: WriteBarrierMode) {
        self.internal.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSDisplayNamesFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSDisplayNamesFlags) { self.flags.store(value); }

    #[inline]
    pub unsafe fn set_style(&self, style: JSDisplayNamesStyle) {
        // DCHECK(Flags::StyleBits::is_valid(style));
        self.set_flags(self.flags().with_style(style));
    }

    #[inline]
    pub unsafe fn style(&self) -> JSDisplayNamesStyle { self.flags().style() }

    #[inline]
    pub unsafe fn set_fallback(&self, fallback: JSDisplayNamesFallback) {
        // DCHECK(Flags::FallbackBit::is_valid(fallback));
        self.set_flags(self.flags().with_fallback(fallback));
    }

    #[inline]
    pub unsafe fn fallback(&self) -> JSDisplayNamesFallback { self.flags().fallback() }

    #[inline]
    pub unsafe fn set_language_display(&self, language_display: LanguageDisplay) {
        // DCHECK(Flags::LanguageDisplayBit::is_valid(language_display));
        self.set_flags(self.flags().with_language_display(language_display));
    }

    #[inline]
    pub unsafe fn language_display(&self) -> LanguageDisplay { self.flags().language_display() }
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

pub unsafe fn is_unicode_script_subtag(value: Ptr<string>) -> bool {
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    construct_2(builder.raw());
    let _builder = rt::guard(builder);
    {
        rt::temp!(t, Locale);
        build_mut(
            t.p().raw(),
            set_script(builder.raw(), rt::same_bytes(StringPiece::from_string(value))),
            status.p().raw(),
        );
        t.live();
    }
    u_success(status) != 0
}

pub unsafe fn is_unicode_region_subtag(value: Ptr<string>) -> bool {
    if value.empty() {
        return false;
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(builder, LocaleBuilder);
    construct_2(builder.raw());
    let _builder = rt::guard(builder);
    {
        rt::temp!(t, Locale);
        build_mut(
            t.p().raw(),
            set_region(builder.raw(), rt::same_bytes(StringPiece::from_string(value))),
            status.p().raw(),
        );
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
    pub vptr: Ptr<rt::Table>,
}

impl DisplayNamesInternal {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::DisplayNamesInternal;

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(DISPLAY_NAMES_INTERNAL_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DisplayNamesInternalVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn type_(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<DisplayNamesInternalVtable>>()).type_)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn locale(&self, ret: Ptr<Locale>) {
        ((*self.p().cast::<Ptr<DisplayNamesInternalVtable>>()).locale)(ret.raw(), self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        ((*self.p().cast::<Ptr<DisplayNamesInternalVtable>>()).of)(ret.raw(), self.p().raw(), isolate.raw(), code.raw())
    }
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
        type_info: ptr::null(),
        slots: DisplayNamesInternalVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub ldn: unique_ptr<LocaleDisplayNames, default_delete<LocaleDisplayNames>>,
    pub style: JSDisplayNamesStyle,
}

rt::derives!(LocaleDisplayNamesCommon, base: DisplayNamesInternal);

impl LocaleDisplayNamesCommon {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: DisplayNamesInternal::new(), ldn: unique_ptr::new(), style };
        this.vptr = Ptr::new(rt::table!(LOCALE_DISPLAY_NAMES_COMMON_VTABLE));
        let sub: UDisplayContext = if fallback { UDISPCTX_SUBSTITUTE } else { UDISPCTX_NO_SUBSTITUTE };
        let dialect_context: UDisplayContext = if dialect { UDISPCTX_DIALECT_NAMES } else { UDISPCTX_STANDARD_NAMES };
        let mut display_context: [UDisplayContext; 4] =
            [to_u_display_context(this.style), dialect_context, UDISPCTX_CAPITALIZATION_NONE, sub];
        this.ldn.reset::<(), (), (), ()>(Ptr::new(create_instance_u_display_context(
            locale.raw(),
            display_context.p().raw() as *mut UDisplayContext,
            4,
        )));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCALE_DISPLAY_NAMES_COMMON_VTABLE));
        self.ldn.destroy::<(), (), (), ()>();
        DisplayNamesInternal::destroy(self);
    }

    #[inline]
    pub unsafe fn locale(&self, ret: Ptr<Locale>) {
        let object = self.ldn.arrow();
        construct_copy(
            ret.raw(),
            Ptr::new(((*object.cast::<Ptr<LocaleDisplayNamesVtable>>()).get_locale)(object.raw())).raw(),
        );
    }

    #[inline]
    pub unsafe fn locale_display_names(&self) -> Ptr<LocaleDisplayNames> { self.ldn.get() }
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
        type_info: ptr::null(),
        slots: LocaleDisplayNamesCommonVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_: |p0| rt::pure_virtual(),
            locale: |p0, p1| unsafe { (*p1).locale(Ptr::new(p0)) },
            of: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageNames {
    pub base: LocaleDisplayNamesCommon,
}

rt::derives!(LanguageNames, base: LocaleDisplayNamesCommon);

impl LanguageNames {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.vptr = Ptr::new(rt::table!(LANGUAGE_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocaleDisplayNamesCommon::destroy(self); }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<i8> { c"language".p() }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        let mut status = U_ZERO_ERROR;
        // 1.a If code does not match the unicode_language_id production, throw a
        // range_error exception.
        rt::local!(tag_locale, Locale);
        for_language_tag(
            tag_locale.raw(),
            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                rt::local!(v, StringPiece);
                construct_from_str(v.raw(), code.raw());
                *v
            }),
            status.p().raw(),
        );
        let _tag_locale = rt::guard(tag_locale);
        rt::local!(l, Locale);
        construct_with_language(l.raw(), get_base_name(tag_locale.raw()), ptr::null(), ptr::null(), ptr::null());
        let _l = rt::guard(l);
        if u_failure(status) != 0
            || (*tag_locale).ne(l)
            || !JSLocale::starts_with_unicode_language_id(string_view::from_value(code))
        {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        // 1.b If is_structurally_valid_language_tag(code) is false, throw a range_error
        // exception.

        // 1.c Set code to CanonicalizeUnicodeLocaleId(code).
        canonicalize(l.raw(), status.p().raw());
        rt::object!(string, mut checked = l.to_language_tag(status.p()));
        if u_failure(status) != 0 {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = self.locale_display_names();
        ((*object.cast::<Ptr<LocaleDisplayNamesVtable>>()).locale_display_name_2)(
            object.raw(),
            checked.c_str().raw(),
            result.raw(),
        );
        just_copy_2(ret, result);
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
    type_info: ptr::null(),
    slots: LanguageNamesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_: |p0| unsafe { (*p0).type_().raw() as *const i8 },
        locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
        of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionNames {
    pub base: LocaleDisplayNamesCommon,
}

rt::derives!(RegionNames, base: LocaleDisplayNamesCommon);

impl RegionNames {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.vptr = Ptr::new(rt::table!(REGION_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocaleDisplayNamesCommon::destroy(self); }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<i8> { c"region".p() }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        rt::scoped!(string, code_str = string::with_value(code, rt::zeroed!(allocator<i8>)));
        if !is_unicode_region_subtag(code_str.p()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = self.locale_display_names();
        ((*object.cast::<Ptr<LocaleDisplayNamesVtable>>()).region_display_name)(
            object.raw(),
            code_str.c_str().raw(),
            result.raw(),
        );
        just_copy_2(ret, result);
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
    type_info: ptr::null(),
    slots: RegionNamesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_: |p0| unsafe { (*p0).type_().raw() as *const i8 },
        locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
        of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptNames {
    pub base: LocaleDisplayNamesCommon,
}

rt::derives!(ScriptNames, base: LocaleDisplayNamesCommon);

impl ScriptNames {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self { base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect) };
        this.vptr = Ptr::new(rt::table!(SCRIPT_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocaleDisplayNamesCommon::destroy(self); }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<i8> { c"script".p() }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        rt::scoped!(string, code_str = string::with_value(code, rt::zeroed!(allocator<i8>)));
        if !is_unicode_script_subtag(code_str.p()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        rt::object!(result = UnicodeString::construct());
        let object = self.locale_display_names();
        ((*object.cast::<Ptr<LocaleDisplayNamesVtable>>()).script_display_name)(
            object.raw(),
            code_str.c_str().raw(),
            result.raw(),
        );
        just_copy_2(ret, result);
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
    type_info: ptr::null(),
    slots: ScriptNamesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_: |p0| unsafe { (*p0).type_().raw() as *const i8 },
        locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
        of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyValueDisplayNames {
    pub base: LocaleDisplayNamesCommon,
    pub key: string,
    pub prevent_fallback: bool,
}

rt::derives!(KeyValueDisplayNames, base: LocaleDisplayNamesCommon);

impl KeyValueDisplayNames {
    #[inline]
    pub unsafe fn new(
        locale: Ptr<Locale>,
        style: JSDisplayNamesStyle,
        fallback: bool,
        dialect: bool,
        key: Ptr<i8>,
        prevent_fallback: bool,
    ) -> Self {
        let mut this = Self {
            base: LocaleDisplayNamesCommon::new(locale, style, fallback, dialect),
            key: string::with_value(key, rt::zeroed!(allocator<i8>)),
            prevent_fallback,
        };
        this.vptr = Ptr::new(rt::table!(KEY_VALUE_DISPLAY_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(KEY_VALUE_DISPLAY_NAMES_VTABLE));
        self.key.destroy();
        LocaleDisplayNamesCommon::destroy(self);
    }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<i8> { self.key.c_str() }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        rt::scoped!(string, code_str = string::with_value(code, rt::zeroed!(allocator<i8>)));
        rt::object!(result = UnicodeString::construct());
        let object = self.locale_display_names();
        ((*object.cast::<Ptr<LocaleDisplayNamesVtable>>()).key_value_display_name)(
            object.raw(),
            self.key.c_str().raw(),
            code_str.c_str().raw(),
            result.raw(),
        );
        // Work around the issue that the keyValueDisplayNames ignore no
        // substitution and always fallback.
        if self.prevent_fallback && result.length() == 3 && code_str.length() == 3 && {
            rt::temp!(t, UnicodeString);
            (*result).eq_unicode_string({
                construct_with_src(t.p().raw(), code_str.c_str().raw(), -1, UnicodeString::INVARIANT);
                t.live()
            })
        } {
            set_to_bogus(result.raw());
        }
        just_copy_2(ret, result);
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
        type_info: ptr::null(),
        slots: KeyValueDisplayNamesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_: |p0| unsafe { (*p0).type_().raw() as *const i8 },
            locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
            of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyNames {
    pub base: KeyValueDisplayNames,
}

rt::derives!(CurrencyNames, base: KeyValueDisplayNames);

impl CurrencyNames {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this = Self {
            base: KeyValueDisplayNames::new(locale, style, fallback, dialect, c"currency".p(), fallback == false),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CURRENCY_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { KeyValueDisplayNames::destroy(self); }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        rt::scoped!(string, code_str = string::with_value(code, rt::zeroed!(allocator<i8>)));
        if !Intl::is_well_formed_currency(code_str.to_basic_string_view()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        KeyValueDisplayNames::of(self, ret, isolate, code);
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
    type_info: ptr::null(),
    slots: CurrencyNamesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_: |p0| unsafe { Ptr::new(p0 as *mut KeyValueDisplayNames).type_().raw() as *const i8 },
        locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
        of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarNames {
    pub base: KeyValueDisplayNames,
}

rt::derives!(CalendarNames, base: KeyValueDisplayNames);

impl CalendarNames {
    #[inline]
    pub unsafe fn new(locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool, dialect: bool) -> Self {
        let mut this =
            Self { base: KeyValueDisplayNames::new(locale, style, fallback, dialect, c"calendar".p(), false) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CALENDAR_NAMES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { KeyValueDisplayNames::destroy(self); }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        rt::scoped!(string, code_str = string::with_value(code, rt::zeroed!(allocator<i8>)));
        if !Intl::is_well_formed_calendar(code_str.to_basic_string_view()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        KeyValueDisplayNames::of(
            self,
            ret,
            isolate,
            if strcmp(code.raw(), c"gregory".as_ptr()) == 0 {
                c"gregorian".p()
            } else if strcmp(code.raw(), c"ethioaa".as_ptr()) == 0 {
                c"ethiopic-amete-alem".p()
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
    type_info: ptr::null(),
    slots: CalendarNamesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        type_: |p0| unsafe { Ptr::new(p0 as *mut KeyValueDisplayNames).type_().raw() as *const i8 },
        locale: |p0, p1| unsafe { Ptr::new(p1 as *mut LocaleDisplayNamesCommon).locale(Ptr::new(p0)) },
        of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
    },
},));

pub unsafe fn style_to_u_date_time_pg_display_width(style: JSDisplayNamesStyle) -> UDateTimePGDisplayWidth {
    match style {
        JSDisplayNamesStyle::Long => UDATPG_WIDE,
        JSDisplayNamesStyle::Short => UDATPG_ABBREVIATED,
        JSDisplayNamesStyle::Narrow => UDATPG_NARROW,
    }
}

pub unsafe fn string_to_u_date_time_pattern_field(code: Ptr<i8>) -> UDateTimePatternField {
    match *code.add(0) as u8 {
        b'd' => {
            if strcmp(code.raw(), c"day".as_ptr()) == 0 {
                return UDATPG_DAY_FIELD;
            }
            if strcmp(code.raw(), c"dayPeriod".as_ptr()) == 0 {
                return UDATPG_DAYPERIOD_FIELD;
            }
        }
        b'e' => {
            if strcmp(code.raw(), c"era".as_ptr()) == 0 {
                return UDATPG_ERA_FIELD;
            }
        }
        b'h' => {
            if strcmp(code.raw(), c"hour".as_ptr()) == 0 {
                return UDATPG_HOUR_FIELD;
            }
        }
        b'm' => {
            if strcmp(code.raw(), c"minute".as_ptr()) == 0 {
                return UDATPG_MINUTE_FIELD;
            }
            if strcmp(code.raw(), c"month".as_ptr()) == 0 {
                return UDATPG_MONTH_FIELD;
            }
        }
        b'q' => {
            if strcmp(code.raw(), c"quarter".as_ptr()) == 0 {
                return UDATPG_QUARTER_FIELD;
            }
        }
        b's' => {
            if strcmp(code.raw(), c"second".as_ptr()) == 0 {
                return UDATPG_SECOND_FIELD;
            }
        }
        b't' => {
            if strcmp(code.raw(), c"timeZoneName".as_ptr()) == 0 {
                return UDATPG_ZONE_FIELD;
            }
        }
        b'w' => {
            if strcmp(code.raw(), c"weekOfYear".as_ptr()) == 0 {
                return UDATPG_WEEK_OF_YEAR_FIELD;
            }
            if strcmp(code.raw(), c"weekday".as_ptr()) == 0 {
                return UDATPG_WEEKDAY_FIELD;
            }
        }
        b'y' => {
            if strcmp(code.raw(), c"year".as_ptr()) == 0 {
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
    pub generator: unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>,
}

rt::derives!(DateTimeFieldNames, base: DisplayNamesInternal);

impl DateTimeFieldNames {
    #[inline]
    pub unsafe fn construct(&self, locale: Ptr<Locale>, style: JSDisplayNamesStyle, fallback: bool) {
        *self.p().cast::<DisplayNamesInternal>().m() = DisplayNamesInternal::new();
        self.m().vptr = Ptr::new(rt::table!(DATE_TIME_FIELD_NAMES_VTABLE));
        construct_copy(self.locale.p().raw(), locale.raw());
        self.m().width = style_to_u_date_time_pg_display_width(style);
        self.m().generator = unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::new();
        let mut status = U_ZERO_ERROR;
        self.generator.reset::<(), (), (), ()>(Ptr::new(create_instance_3(self.locale.p().raw(), status.p().raw())));
        rt::dcheck!(u_success(status) != 0);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DATE_TIME_FIELD_NAMES_VTABLE));
        self.generator.destroy::<(), (), (), ()>();
        dispose_9(self.locale.p().raw());
        DisplayNamesInternal::destroy(self);
    }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<i8> { c"dateTimeField".p() }

    #[inline]
    pub unsafe fn locale(&self, ret: Ptr<Locale>) { construct_copy(ret.raw(), self.locale.p().raw()); }

    #[inline]
    pub unsafe fn of(&self, ret: Ptr<Maybe<UnicodeString>>, isolate: Ptr<Isolate>, code: Ptr<i8>) {
        let field = string_to_u_date_time_pattern_field(code);
        if field == UDATPG_FIELD_COUNT {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidArgument), ret);
        }
        rt::temp!(t, UnicodeString);
        get_field_display_name(t.p().raw(), self.generator.arrow().raw(), field, self.width);
        just_3(ret, t.live());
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
        type_info: ptr::null(),
        slots: DateTimeFieldNamesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            type_: |p0| unsafe { (*p0).type_().raw() as *const i8 },
            locale: |p0, p1| unsafe { (*p1).locale(Ptr::new(p0)) },
            of: |p0, p1, p2, p3| unsafe { (*p1).of(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3)) },
        },
    },));

pub unsafe fn create_internal(
    locale: Ptr<Locale>,
    style: JSDisplayNamesStyle,
    type_: Type,
    fallback: bool,
    dialect: bool,
) -> Ptr<DisplayNamesInternal> {
    match type_ {
        Type::Language => rt::new_at(
            rt::operator_new(size_of::<LanguageNames>()).cast::<LanguageNames>(),
            LanguageNames::new(locale, style, fallback, dialect),
        )
        .base
        .base
        .p(),
        Type::Region => rt::new_at(
            rt::operator_new(size_of::<RegionNames>()).cast::<RegionNames>(),
            RegionNames::new(locale, style, fallback, false),
        )
        .base
        .base
        .p(),
        Type::Script => rt::new_at(
            rt::operator_new(size_of::<ScriptNames>()).cast::<ScriptNames>(),
            ScriptNames::new(locale, style, fallback, false),
        )
        .base
        .base
        .p(),
        Type::Currency => rt::new_at(
            rt::operator_new(size_of::<CurrencyNames>()).cast::<CurrencyNames>(),
            CurrencyNames::new(locale, style, fallback, false),
        )
        .base
        .base
        .base
        .p(),
        Type::Calendar => rt::new_at(
            rt::operator_new(size_of::<CalendarNames>()).cast::<CalendarNames>(),
            CalendarNames::new(locale, style, fallback, false),
        )
        .base
        .base
        .base
        .p(),
        Type::DateTimeField => {
            let p = rt::operator_new(size_of::<DateTimeFieldNames>()).cast::<DateTimeFieldNames>();
            p.construct(locale, style, fallback);
            p.cast()
        }
        _ => unreachable!(),
    }
}

impl JSDisplayNames {
    /// Creates display names object with properties derived from input
    /// locales and options.
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        let mut options = <DirectHandle<JSReceiver>>::new();
        // 3. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Self>>::new());
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 4. Let options be ? GetOptionsObject(options).
        assign_return_on_exception!(options.p(), get_options_object(isolate, input_options, service));
        // Note: No need to create a record. It's not observable.
        // 5. Let opt be a new Record.

        // 6. Let localeData be %DisplayNames%.[[LocaleData]].

        // 7. Let matcher be ? GetOption(options, "localeMatcher", "string", «
        // "lookup", "best fit" », "best fit").
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        // 8. Set opt.[[localeMatcher]] to matcher.
        let matcher = maybe_locale_matcher.from_just();
        // https://tc39.es/ecma402/#sec-Intl.DisplayNames-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // «  ».
        // 9. Let r be ResolveLocale(%DisplayNames%.[[AvailableLocales]],
        //     requestedLocales, opt, %DisplayNames%.[[RelevantExtensionKeys]]).
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::object!(t = SetStringString::construct());
            rt::object!(
                Maybe<ResolvedLocale>,
                t_2 = Intl::resolve_locale(isolate, a, requested_locales.p(), matcher, t)
            );
            !t_2.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        // 10. Let s be ? GetOption(options, "style", "string",
        //                          «"long", "short", "narrow"», "long").
        let maybe_style = get_string_option_string_view::<JSDisplayNamesStyle>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
                string_view::of(c"long"),
                string_view::of(c"short"),
                string_view::of(c"narrow"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSDisplayNamesStyle, 3> {
                __elems: [JSDisplayNamesStyle::Long, JSDisplayNamesStyle::Short, JSDisplayNamesStyle::Narrow],
            })),
            optional_2::from_value(JSDisplayNamesStyle::Long),
        );
        maybe_return!(maybe_style, MaybeDirectHandle::<Self>::new());
        let style_enum = maybe_style.from_just();
        // 11. Set displayNames.[[Style]] to style.

        // 12. Let type be ? GetOption(options, "type", "string", « "language",
        // "region", "script", "currency" , "calendar", "dateTimeField", "unit"»,
        // undefined).
        let maybe_type = get_string_option_string_view::<Type>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().type_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_6::<string_view>(Ptr::to(&mut [
                string_view::of(c"language"),
                string_view::of(c"region"),
                string_view::of(c"script"),
                string_view::of(c"currency"),
                string_view::of(c"calendar"),
                string_view::of(c"dateTimeField"),
            ])))),
            span::from_array(Ptr::to(&mut array::<Type, 6> {
                __elems: [
                    Type::Language,
                    Type::Region,
                    Type::Script,
                    Type::Currency,
                    Type::Calendar,
                    Type::DateTimeField,
                ],
            })),
            optional_2::from_value(Type::Undefined),
        );
        maybe_return!(maybe_type, MaybeDirectHandle::<Self>::new());
        let type_enum = maybe_type.from_just();
        // 13. If type is undefined, throw a TypeError exception.
        if matches!(type_enum, Type::Undefined) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::InvalidArgument));
        }
        // 14. Set displayNames.[[Type]] to type.

        // 15. Let fallback be ? GetOption(options, "fallback", "string",
        //     « "code", "none" », "code").
        let maybe_fallback = get_string_option_string_view::<JSDisplayNamesFallback>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().fallback_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"code"),
                string_view::of(c"none"),
            ])))),
            span::from_array(Ptr::to(&mut array::<JSDisplayNamesFallback, 2> {
                __elems: [JSDisplayNamesFallback::Code, JSDisplayNamesFallback::None],
            })),
            optional_2::from_value(JSDisplayNamesFallback::Code),
        );
        maybe_return!(maybe_fallback, MaybeDirectHandle::<Self>::new());
        let fallback_enum = maybe_fallback.from_just();
        // 16. Set displayNames.[[Fallback]] to fallback.

        let mut language_display_enum = LanguageDisplay::Dialect;
        // 24. Let languageDisplay be ? GetOption(options, "languageDisplay",
        // "string", « "dialect", "standard" », "dialect").
        let maybe_language_display = get_string_option_string_view::<LanguageDisplay>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().language_display_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"dialect"),
                string_view::of(c"standard"),
            ])))),
            span::from_array(Ptr::to(&mut array::<LanguageDisplay, 2> {
                __elems: [LanguageDisplay::Dialect, LanguageDisplay::Standard],
            })),
            optional_2::from_value(LanguageDisplay::Dialect),
        );
        maybe_return!(maybe_language_display, MaybeDirectHandle::<Self>::new());
        // 25. If type is "language", then
        if matches!(type_enum, Type::Language) {
            // a. Set displayNames.[[LanguageDisplay]] to languageDisplay.
            language_display_enum = maybe_language_display.from_just();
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
            internal = <shared_ptr<DisplayNamesInternal>>::with_ptr::<
                shared_ptr_shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
            >(create_internal(
                icu_locale,
                style_enum,
                type_enum,
                matches!(fallback_enum, JSDisplayNamesFallback::Code),
                matches!(language_display_enum, LanguageDisplay::Dialect)
            ))
        );
        if eq_value_ptrrtcvoid(internal, Ptr::null()) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
        }
        let managed_internal = <DirectHandle<CppGCManaged<DisplayNamesInternal>>>::from_handle(CppGCManaged::<
            DisplayNamesInternal,
        >::create(
            isolate,
            0,
            shared_ptr::new_move(internal.p()),
            AllocationType::Young,
        ));
        let display_names = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            factory.new_fast_or_slow_js_object_from_map(map),
        ));
        display_names.set_flags(JSDisplayNamesFlags::new(0));
        display_names.set_style(style_enum);
        display_names.set_fallback(fallback_enum);
        display_names.set_language_display(language_display_enum);
        display_names.set_internal(managed_internal.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Return displayNames.
        MaybeDirectHandle::from_direct_handle(display_names)
    }
}

rt::forward!(JSDisplayNames as Make: make(isolate: Ptr<Isolate>, map: DirectHandle<Map>, locales: DirectHandle<Object, Handle<Object>>, input_options: DirectHandle<Object, Handle<Object>>, service: Ptr<i8>) -> MaybeDirectHandle<JSDisplayNames> = Self::make);

impl JSDisplayNames {
    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
    pub unsafe fn resolved_options(isolate: Ptr<Isolate>, display_names: DirectHandle<Self>) -> DirectHandle<JSObject> {
        let factory = isolate.factory();
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        rt::scoped!(
            CppGCManagedPtr<DisplayNamesInternal>,
            internal = display_names.internal().ptr::<{ TypeIdForManaged::<DisplayNamesInternal>::VALUE as u32 }>()
        );
        rt::local!(maybe_locale, Maybe<string>);
        {
            rt::temp!(t, Locale);
            internal.arrow_mut().locale(t.p());
            Intl::to_language_tag(maybe_locale, t.live());
        }
        let _maybe_locale = rt::guard(maybe_locale);
        // DCHECK(maybe_locale.is_just());
        let locale: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        maybe_locale.from_just_string_basic_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        let style = <DirectHandle<String>>::from_handle(display_names.style_as_string(isolate));
        let type_ = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(internal.arrow_mut().type_(), AllocationType::Young),
        );
        let fallback = <DirectHandle<String>>::from_handle(display_names.fallback_as_string(isolate));
        let language_display = display_names.language_display_as_string(isolate);
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.locale_string()),
            DirectHandle::from_direct_handle(locale),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_locale.from_just());
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.style_string()),
            DirectHandle::from_direct_handle(style),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_style.from_just());
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.type_string()),
            DirectHandle::from_direct_handle(type_),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_type.from_just());
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.fallback_string()),
            DirectHandle::from_direct_handle(fallback),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_fallback.from_just());
        if strcmp(c"language".as_ptr(), internal.arrow_mut().type_().raw()) == 0 {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(factory.language_display_string()),
                DirectHandle::from_direct_handle(language_display),
                just(ShouldThrow::DontThrow),
            );
            // DCHECK(maybe_create_language_display.from_just());
        }
        options
    }

    /// https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
    pub unsafe fn of(
        isolate: Ptr<Isolate>,
        display_names: DirectHandle<Self>,
        code_obj: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut code = <DirectHandle<String>>::new();
        if !Object::to_string_object_handle(isolate, code_obj).to_direct_handle_direct_handle_ptr(code.p()) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(
            CppGCManagedPtr<DisplayNamesInternal>,
            internal = display_names.internal().ptr::<{ TypeIdForManaged::<DisplayNamesInternal>::VALUE as u32 }>()
        );
        rt::local!(maybe_result, Maybe<UnicodeString>);
        internal.arrow_mut().of(maybe_result, isolate, rt::scoped(code.to_c_string(Ptr::null())).0.get());
        let _maybe_result = rt::guard(maybe_result);
        if maybe_result.is_empty_2() {
            return MaybeDirectHandle::from_direct_handle_2(DirectHandle::<Object, Handle<Object>>::new());
        }
        rt::object!(UnicodeString, result = maybe_result.from_just_unicode_string());
        if result.is_bogus() != 0 {
            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
        }
        MaybeDirectHandle::from_handle::<String, _>(Intl::to_string(isolate, result).to_handle_checked())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCalendar {
    pub _empty: u8,
}

impl CheckCalendar {
    #[inline]
    pub unsafe fn key() -> Ptr<i8> { c"calendar".p() }

    #[inline]
    pub unsafe fn path() -> Ptr<i8> { Ptr::null() }
}

rt::forward!(CheckCalendar as Key: key() -> Ptr<i8> = Self::key);
rt::forward!(CheckCalendar as Path: path() -> Ptr<i8> = Self::path);

impl JSDisplayNames {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { AVAILABLE_LOCALES.p().pointer::<24>().get() }
}

pub static AVAILABLE_LOCALES: rt::Global<LazyInstanceImplCheckCalendar_2> = rt::Global::zeroed();

impl JSDisplayNames {
    pub unsafe fn style_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.style() {
            JSDisplayNamesStyle::Long => Handle_2::<String>::from_handle(isolate.factory().long_string()),
            JSDisplayNamesStyle::Short => Handle_2::<String>::from_handle(isolate.factory().short_string()),
            JSDisplayNamesStyle::Narrow => Handle_2::<String>::from_handle(isolate.factory().narrow_string()),
        }
    }

    pub unsafe fn fallback_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.fallback() {
            JSDisplayNamesFallback::Code => Handle_2::<String>::from_handle(isolate.factory().code_string()),
            JSDisplayNamesFallback::None => Handle_2::<String>::from_handle(isolate.factory().none_string()),
        }
    }

    pub unsafe fn language_display_as_string(&self, isolate: Ptr<Isolate>) -> DirectHandle<String> {
        match self.language_display() {
            LanguageDisplay::Dialect => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().dialect_string())
            }
            LanguageDisplay::Standard => {
                <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().standard_string())
            }
        }
    }
}

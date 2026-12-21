// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-date-time-format-inl.h, src/objects/js-date-time-format.cc, src/objects/js-date-time-format.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports;
use crate::imports::{
    append_i32, assign_move, assign_move_unicode_string, assign_unicode_string, clone, clone_3, construct_3,
    construct_6, construct_7, construct_copy, construct_copy_field_position_iterator, construct_copy_unicode_string,
    construct_from_i32, construct_from_str, construct_from_str_2, construct_move_unicode_string,
    construct_with_language, construct_with_pattern_and_locale, create_date_instance, create_date_time_instance,
    create_default, create_instance_3, create_instance_for_skeleton, create_instance_time_zone,
    create_instance_unicode_string, create_time_instance, create_time_zone, format, format_to_value,
    format_with_pos_iter, get_base_name, get_best_pattern, get_canonical_id, get_country, get_default_hour_cycle,
    get_gmt, get_language, get_name, get_smp_fmt_locale, get_static_class_id_2, next_with_fp, operator_new,
    set_gregorian_change, set_time_zone, set_unicode_keyword_value, static_get_skeleton, strcmp, strncmp,
};
use crate::include::v8_maybe;
use crate::include::v8_internal::{ICU_DATE_INTERVAL_FORMAT_TAG, ICU_SIMPLE_DATE_FORMAT_TAG};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, NewWithZone, just, just_copy};
use crate::lib::array::{array, to_array_2, to_array_4};
use crate::lib::functional::{equal_to, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapStringBasicStringString, MapStringConst, map, ne};
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    Call, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, shared_ptr,
    shared_ptr_shared_ptr_default_delete, static_pointer_cast_u_memory, unique_ptr, unique_ptr_2,
};
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, OptionalUnicodeString, __optional_destruct_base, __optional_storage_base,
    optional_2, optional_3,
};
use crate::lib::set::{SetStringString, SetU16};
use crate::lib::span::span;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR, u_failure, u_success};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, CalendarVtable};
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::{DateFormat, DateFormatVtable, EStyle};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{
    DateIntervalFormat, DateIntervalFormatVtable, FormattedDateInterval,
};
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::{
    ConstrainedFieldPosition, FormattedValue, FormattedValueVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::gregocal::GregorianCalendar;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::{SimpleDateFormat, SimpleDateFormatVtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZoneVtable};
use crate::lib::third_party::icu::source::i18n::unicode::udat::{
    UDAT_AM_PM_FIELD, UDAT_AM_PM_MIDNIGHT_NOON_FIELD, UDAT_DATE_FIELD, UDAT_DAY_OF_WEEK_FIELD, UDAT_DOW_LOCAL_FIELD,
    UDAT_ERA_FIELD, UDAT_EXTENDED_YEAR_FIELD, UDAT_FLEXIBLE_DAY_PERIOD_FIELD, UDAT_FRACTIONAL_SECOND_FIELD,
    UDAT_HOUR0_FIELD, UDAT_HOUR1_FIELD, UDAT_HOUR_CYCLE_11, UDAT_HOUR_CYCLE_12, UDAT_HOUR_CYCLE_23, UDAT_HOUR_CYCLE_24,
    UDAT_HOUR_OF_DAY0_FIELD, UDAT_HOUR_OF_DAY1_FIELD, UDAT_MINUTE_FIELD, UDAT_MONTH_FIELD, UDAT_RELATED_YEAR_FIELD,
    UDAT_SECOND_FIELD, UDAT_STANDALONE_DAY_FIELD, UDAT_STANDALONE_MONTH_FIELD, UDAT_TIMEZONE_FIELD,
    UDAT_TIMEZONE_GENERIC_FIELD, UDAT_TIMEZONE_ISO_FIELD, UDAT_TIMEZONE_ISO_LOCAL_FIELD,
    UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD, UDAT_TIMEZONE_RFC_FIELD, UDAT_TIMEZONE_SPECIAL_FIELD, UDAT_YEAR_FIELD,
    UDAT_YEAR_NAME_FIELD, UDAT_YEAR_WOY_FIELD, UDateFormatField, UDateFormatHourCycle,
};
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::UDATPG_MATCH_HOUR_FIELD_LENGTH;
use crate::lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_DATE_INTERVAL_SPAN;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::tree::{
    TreeNodeStringConst, __tree_iterator, __tree_node, __tree_node_2, __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::utility::{
    PairStringBasicStringCalendar, PairStringBasicStringDateTimePatternGenerator,
    PairStringBasicStringSimpleDateFormat, make_pair_3, pair,
};
use crate::lib::vector::vector;
use crate::opaque::{ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeSimpleDateFormat};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4,
    BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8, BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::bounds::is_in_range_i8;
use crate::src::base::lazy_instance::{Construct, DefaultConstructTrait, LazyInstanceImpl};
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_map::{
    SmallMapCalendar, SmallMapDateTimePatternGenerator, SmallMapDefaultInit, SmallMapSimpleDateFormat, SmallMap_3,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::transform_i8;
use crate::src::copies::lib::string::{add, add_copy};
use crate::src::date::date::DateCache;
use crate::src::execution::isolate::{
    ICUObjectCacheType, Isolate, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_4, assign_return_on_exception_6, maybe_return, throw_new_error, throw_new_error_2,
    throw_new_error_3, throw_new_error_4,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    is_js_date, is_js_date_time_format, is_js_date_time_format_heap_object, is_js_receiver, is_js_temporal_instant,
    is_js_temporal_plain_date, is_js_temporal_plain_date_time, is_js_temporal_plain_month_day,
    is_js_temporal_plain_time, is_js_temporal_plain_year_month, is_js_temporal_zoned_date_time, is_string,
};
use crate::src::objects::intl_objects::{FormatRangeSourceTracker, Intl, ResolvedLocale};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSObject, JSReceiver};
use crate::src::objects::js_temporal_objects::{
    JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay, JSTemporalPlainTime,
    JSTemporalPlainYearMonth, JSTemporalZonedDateTime, TypeIdForManagedInstant,
};
use crate::src::objects::managed::{Managed, ManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::option_utils::{
    coerce_options_to_object, get_bool_option, get_number_option, get_string_option, get_string_option_2_string_views,
    get_string_option_string_view,
};
use crate::src::objects::string::{FlatContent, InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::Union;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    lib::third_party::icu::source::common::unicode::utypes::U_MEMORY_ALLOCATION_ERROR,
    lib::third_party::icu::source::i18n::unicode::uformattedvalue::UFIELD_CATEGORY_DATE,
    src::objects::object_predicates::is_number,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormat {
    pub base: JSObject,
    pub locale: TaggedMember<String>,
    pub icu_locale: TaggedMember<Foreign>,
    pub icu_simple_date_format: TaggedMember<Foreign>,
    pub icu_date_interval_format: TaggedMember<Foreign>,
    pub bound_format: TaggedMember<Union<JSFunction, Undefined>>,
    pub flags: SmiBitFieldMember<JSDateTimeFormatFlags>,
}

rt::derives!(JSDateTimeFormat, base: JSObject);

/// ecma-402/#sec-todatetimeoptions
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequiredOption {
    Date,
    Time,
    Any,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultsOption {
    Date,
    Time,
    All,
}

/// ecma-402/#sec-properties-of-intl-datetimeformat-instances
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DateTimeStyle {
    Undefined,
    Full,
    Long,
    Medium,
    Short,
}

/// enum for "hourCycle" option.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HourCycle {
    Undefined,
    H11,
    H12,
    H23,
    H24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateTimeFormatFlags {
    pub base: BitFieldGroup<JSDateTimeFormatFlags, u32>,
}

rt::derives!(JSDateTimeFormatFlags, base: BitFieldGroup<JSDateTimeFormatFlags, u32>);

impl JSDateTimeFormatFlags {
    #[inline]
    pub unsafe fn hour_cycle(self) -> HourCycle { self.get::<HourCycle, 0, 3, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_hour_cycle(self, value: HourCycle) -> Self {
        self.with::<HourCycle, 0, 3, { <BitField<HourCycle, 0, 3>>::MASK_HOUR_CYCLE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn date_style(self) -> DateTimeStyle {
        self.get::<DateTimeStyle, 3, 3, { <BitField<DateTimeStyle, 3, 3>>::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_3 }, 0>()
    }

    #[inline]
    pub unsafe fn with_date_style(self, value: DateTimeStyle) -> Self {
        self.with::<DateTimeStyle, 3, 3, { <BitField<DateTimeStyle, 3, 3>>::MASK_DATE_TIME_STYLE }, 0, { BIT_FIELD_SHIFT_3 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn time_style(self) -> DateTimeStyle {
        self.get::<DateTimeStyle, 6, 3, { <BitField<DateTimeStyle, 6, 3>>::MASK_DATE_TIME_STYLE }, { BIT_FIELD_SHIFT_6 }, 0>()
    }

    #[inline]
    pub unsafe fn with_time_style(self, value: DateTimeStyle) -> Self {
        self.with::<DateTimeStyle, 6, 3, { <BitField<DateTimeStyle, 6, 3>>::MASK_DATE_TIME_STYLE }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(self) -> i32 {
        self.get::<i32, 10, 11, { <BitField<i32, 10, 11>>::MASK_I32 }, { BIT_FIELD_SHIFT_10 }, 0>()
    }

    #[inline]
    pub unsafe fn with_explicit_components_in_options(self, value: i32) -> Self {
        self.with::<i32, 10, 11, { <BitField<i32, 10, 11>>::MASK_I32 }, { <BitField<i32, 10, 11>>::MAX }, { BIT_FIELD_SHIFT_10 }, 0, 0>(value)
    }
}

impl DateTimeStyle {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Undefined as i32 || number > Self::Short as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HourCycle {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Undefined as i32 || number > Self::H24 as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSDateTimeFormatFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

rt::forward!(JSDateTimeFormatFlags as New<u32>: new(p1: u32) -> Self = Self::new);

impl JSDateTimeFormat {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn locale(&self) -> Tagged<String> { self.locale.load() }

    #[inline]
    pub unsafe fn set_locale(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.locale.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn icu_locale(&self) -> Tagged<Managed<Locale>> {
        cast::<Managed<Locale>, Foreign, _, _>(self.icu_locale.load())
    }

    #[inline]
    pub unsafe fn set_icu_locale(&self, value: Tagged<Managed<Locale>>, mode: WriteBarrierMode) {
        self.icu_locale.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn icu_simple_date_format(&self) -> Tagged<Managed<SimpleDateFormat>> {
        cast::<Managed<SimpleDateFormat>, Foreign, _, _>(self.icu_simple_date_format.load())
    }

    #[inline]
    pub unsafe fn set_icu_simple_date_format(&self, value: Tagged<Managed<SimpleDateFormat>>, mode: WriteBarrierMode) {
        self.icu_simple_date_format.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn icu_date_interval_format(&self) -> Tagged<Managed<DateIntervalFormat>> {
        cast::<Managed<DateIntervalFormat>, Foreign, _, _>(self.icu_date_interval_format.load())
    }

    #[inline]
    pub unsafe fn set_icu_date_interval_format(
        &self,
        value: Tagged<Managed<DateIntervalFormat>>,
        mode: WriteBarrierMode,
    ) {
        self.icu_date_interval_format.store(self.base.base.base.p(), <Tagged<Foreign>>::from_tagged(value), mode);
    }

    #[inline]
    pub unsafe fn bound_format(&self) -> TaggedUnion<Union<JSFunction, Undefined>> { self.bound_format.load_2() }

    #[inline]
    pub unsafe fn set_bound_format(&self, value: TaggedUnion<Union<JSFunction, Undefined>>, mode: WriteBarrierMode) {
        self.bound_format.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> JSDateTimeFormatFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: JSDateTimeFormatFlags) { self.flags.store(value); }

    /// [has_to_locale_string_time_zone]: true if the timezone is set from
    /// toLocaleStringTimeZone
    #[inline]
    pub unsafe fn has_to_locale_string_time_zone(&self) -> bool {
        self.flags().get::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_to_locale_string_time_zone(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn set_explicit_components_in_options(&self, explicit_components_in_options: i32) {
        self.set_flags(self.flags().with_explicit_components_in_options(explicit_components_in_options));
    }

    #[inline]
    pub unsafe fn explicit_components_in_options(&self) -> i32 { self.flags().explicit_components_in_options() }

    #[inline]
    pub unsafe fn set_hour_cycle(&self, hour_cycle: HourCycle) {
        self.set_flags(self.flags().with_hour_cycle(hour_cycle));
    }

    #[inline]
    pub unsafe fn hour_cycle(&self) -> HourCycle { self.flags().hour_cycle() }

    #[inline]
    pub unsafe fn set_date_style(&self, date_style: DateTimeStyle) {
        self.set_flags(self.flags().with_date_style(date_style));
    }

    #[inline]
    pub unsafe fn date_style(&self) -> DateTimeStyle { self.flags().date_style() }

    #[inline]
    pub unsafe fn set_time_style(&self, time_style: DateTimeStyle) {
        self.set_flags(self.flags().with_time_style(time_style));
    }

    #[inline]
    pub unsafe fn time_style(&self) -> DateTimeStyle { self.flags().time_style() }
}

pub unsafe fn to_hour_cycle_string(ret: Ptr<string>, hc: HourCycle) {
    match hc {
        HourCycle::H11 => {
            *ret.m() = string::with_value(c"h11".p(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H12 => {
            *ret.m() = string::with_value(c"h12".p(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H23 => {
            *ret.m() = string::with_value(c"h23".p(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::H24 => {
            *ret.m() = string::with_value(c"h24".p(), rt::zeroed!(allocator<i8>));
        }
        HourCycle::Undefined => {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        }
    }
}

pub unsafe fn to_hour_cycle(hc: Ptr<string>) -> HourCycle {
    if eq_str(hc, c"h11".p()) {
        return HourCycle::H11;
    }
    if eq_str(hc, c"h12".p()) {
        return HourCycle::H12;
    }
    if eq_str(hc, c"h23".p()) {
        return HourCycle::H23;
    }
    if eq_str(hc, c"h24".p()) {
        return HourCycle::H24;
    }
    HourCycle::Undefined
}

pub unsafe fn to_hour_cycle_u_date_format_hour_cycle(hc: UDateFormatHourCycle) -> HourCycle {
    match hc {
        UDAT_HOUR_CYCLE_11 => HourCycle::H11,
        UDAT_HOUR_CYCLE_12 => HourCycle::H12,
        UDAT_HOUR_CYCLE_23 => HourCycle::H23,
        UDAT_HOUR_CYCLE_24 => HourCycle::H24,
        _ => HourCycle::Undefined,
    }
}

/// The following two functions are hack until we add necessary API to ICU
/// to get default hour cycle for 12 hours system (h11 or h12) or 24 hours system
/// (h23 or h24).
/// From timeData in third_party/icu/source/data/misc/supplementalData.txt
/// we know the preferred values are either h or H.
/// And all allowed values are also h or H except in JP K (h11) is listed before
/// h (h12).
pub unsafe fn default_hour_cycle12(locale: Ptr<Locale>, default_hour_cycle: HourCycle) -> HourCycle {
    if matches!(default_hour_cycle, HourCycle::H11 | HourCycle::H12) {
        return default_hour_cycle;
    }
    if strcmp(get_country(locale.raw()), c"JP".as_ptr()) == 0 {
        return HourCycle::H11;
    }
    HourCycle::H12
}

pub unsafe fn default_hour_cycle24(locale: Ptr<Locale>, default_hour_cycle: HourCycle) -> HourCycle {
    if matches!(default_hour_cycle, HourCycle::H23 | HourCycle::H24) {
        return default_hour_cycle;
    }
    HourCycle::H23
}

pub unsafe fn get_hour_cycle(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<HourCycle> {
    get_string_option_string_view::<HourCycle>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().hour_cycle_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
            string_view::of(c"h11"),
            string_view::of(c"h12"),
            string_view::of(c"h23"),
            string_view::of(c"h24"),
        ])))),
        span::from_array(Ptr::to(&mut array::<HourCycle, 4> {
            __elems: [HourCycle::H11, HourCycle::H12, HourCycle::H23, HourCycle::H24],
        })),
        optional_2::from_value(HourCycle::Undefined),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMap {
    pub vptr: Ptr<rt::Table>,
    pub pattern: Ptr<i8>,
    pub value: Ptr<i8>,
}

impl PatternMap {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PATTERN_MAP_VTABLE)), pattern: other.pattern, value: other.value }
    }
}

rt::forward!(PatternMap as NewWithZone<Ptr<PatternMap>, false, (), (), (), false>: new(other: Ptr<PatternMap>) -> Self = Self::new_copy);

impl PatternMap {
    #[inline]
    pub unsafe fn new<const N: usize, const M: usize>(pattern: Ptr<[i8; N]>, value: Ptr<[i8; M]>) -> Self {
        Self { vptr: Ptr::new(rt::table!(PATTERN_MAP_VTABLE)), pattern: pattern.cast(), value: value.cast() }
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<PatternMapVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternMapVtable {
    pub destroy: unsafe fn(*mut PatternMap),
    pub delete: unsafe fn(*mut PatternMap),
}

impl rt::Destroy for PatternMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternMap) { PatternMap::destroy(&*this) }
}

pub static PATTERN_MAP_VTABLE: rt::Const<(rt::VTable<PatternMapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PatternMapVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DateTimeProperty {
    Weekday,
    Era,
    Year,
    Month,
    Day,
    DayPeriod,
    Hour,
    Minute,
    Second,
    TimeZoneName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItem {
    pub vptr: Ptr<rt::Table>,
    pub bit_shift: i32,
    pub property: DateTimeProperty,
    /// It is important for the pattern in the pairs from longer one to shorter one
    /// if the longer one contains substring of an shorter one.
    pub pairs: vector<PatternMap, allocator<PatternMap>>,
    pub allowed_values: span<string_view>,
}

impl PatternItem {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PATTERN_ITEM_VTABLE)),
            bit_shift: other.bit_shift,
            property: other.property,
            pairs: vector::new_copy_vector(other.pairs.p()),
            allowed_values: other.allowed_values,
        }
    }
}

rt::forward!(PatternItem as NewWithZone<Ptr<PatternItem>, false, (), (), (), false>: new(other: Ptr<PatternItem>) -> Self = Self::new_copy);

impl PatternItem {
    #[inline]
    pub unsafe fn new(
        shift: i32,
        property: DateTimeProperty,
        pairs: Ptr<vector<PatternMap, allocator<PatternMap>>>,
        allowed_values: span<string_view>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(PATTERN_ITEM_VTABLE)),
            bit_shift: shift,
            property,
            pairs: vector::new_move(pairs),
            allowed_values,
        }
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<PatternItemVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_ITEM_VTABLE));
        self.pairs.destroy_2();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItemVtable {
    pub destroy: unsafe fn(*mut PatternItem),
    pub delete: unsafe fn(*mut PatternItem),
}

impl rt::Destroy for PatternItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternItem) { PatternItem::destroy(&*this) }
}

pub static PATTERN_ITEM_VTABLE: rt::Const<(rt::VTable<PatternItemVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PatternItemVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub static _2_DIGIT_NUMERIC: rt::Const<array<string_view, 2>> =
    rt::Const::new(array::<string_view, 2> { __elems: [string_view::of(c"2-digit"), string_view::of(c"numeric")] });

pub unsafe fn build_pattern_items(ret: Ptr<vector<PatternItem, allocator<PatternItem>>>) {
    *ret.m() = {
        rt::temp!(t, [PatternMap; 6]);
        rt::temp!(t_2, vector<PatternMap, allocator<PatternMap>>);
        rt::temp!(t_3, [PatternMap; 3]);
        rt::temp!(t_4, vector<PatternMap, allocator<PatternMap>>);
        rt::temp!(t_5, [PatternMap; 4]);
        rt::temp!(t_6, vector<PatternMap, allocator<PatternMap>>);
        rt::temp!(t_7, [PatternItem; 3]);
        let a = t_7.p().cast::<PatternItem>();
        let a_2 = t.p().cast::<PatternMap>();
        *a_2.m() = PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"EEEEE\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a_2.add(1).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"EEEE\0")), Ptr::new(rt::literal(b"long\0")));
        *a_2.add(2).m() = PatternMap::new::<4, 6>(Ptr::new(rt::literal(b"EEE\0")), Ptr::new(rt::literal(b"short\0")));
        *a_2.add(3).m() =
            PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"ccccc\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a_2.add(4).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"cccc\0")), Ptr::new(rt::literal(b"long\0")));
        *a_2.add(5).m() = PatternMap::new::<4, 6>(Ptr::new(rt::literal(b"ccc\0")), Ptr::new(rt::literal(b"short\0")));
        *t_2.p().m() =
            vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.live().raw()));
        *a.m() = PatternItem::new(
            BIT_FIELD_SHIFT_3,
            DateTimeProperty::Weekday,
            t_2.live(),
            span::from_array::<3>(NARROW_LONG_SHORT.p()),
        );
        *t_3.p().m() = [
            PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"GGGGG\0")), Ptr::new(rt::literal(b"narrow\0"))),
            PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"GGGG\0")), Ptr::new(rt::literal(b"long\0"))),
            PatternMap::new::<4, 6>(Ptr::new(rt::literal(b"GGG\0")), Ptr::new(rt::literal(b"short\0"))),
        ];
        *t_4.p().m() =
            vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t_3.live().raw()));
        *a.add(1).m() = PatternItem::new(
            BIT_FIELD_SHIFT_0,
            DateTimeProperty::Era,
            t_4.live(),
            span::from_array::<3>(NARROW_LONG_SHORT.p()),
        );
        *t_5.p().m() = [
            PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"yy\0")), Ptr::new(rt::literal(b"2-digit\0"))),
            PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"y\0")), Ptr::new(rt::literal(b"numeric\0"))),
            PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"YY\0")), Ptr::new(rt::literal(b"2-digit\0"))),
            PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"Y\0")), Ptr::new(rt::literal(b"numeric\0"))),
        ];
        *t_6.p().m() =
            vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t_5.live().raw()));
        *a.add(2).m() = PatternItem::new(
            BIT_FIELD_SHIFT_1,
            DateTimeProperty::Year,
            t_6.live(),
            span::from_array::<2>(_2_DIGIT_NUMERIC.p()),
        );
        vector::from_initializer_list_initializer_list(initializer_list::<PatternItem>::of(t_7.live().raw()))
    };
    let _items = rt::guard(ret);
    // Sometimes we get L instead of M for month - standalone name.
    {
        rt::temp!(t, [PatternMap; 10]);
        let a = t.p().cast::<PatternMap>();
        *a.m() = PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"MMMMM\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a.add(1).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"MMMM\0")), Ptr::new(rt::literal(b"long\0")));
        *a.add(2).m() = PatternMap::new::<4, 6>(Ptr::new(rt::literal(b"MMM\0")), Ptr::new(rt::literal(b"short\0")));
        *a.add(3).m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"MM\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(4).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"M\0")), Ptr::new(rt::literal(b"numeric\0")));
        *a.add(5).m() = PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"LLLLL\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a.add(6).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"LLLL\0")), Ptr::new(rt::literal(b"long\0")));
        *a.add(7).m() = PatternMap::new::<4, 6>(Ptr::new(rt::literal(b"LLL\0")), Ptr::new(rt::literal(b"short\0")));
        *a.add(8).m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"LL\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(9).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"L\0")), Ptr::new(rt::literal(b"numeric\0")));
        rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.live().raw())));
        rt::scoped!(
            PatternItem,
            t_3 = PatternItem::new(
                BIT_FIELD_SHIFT_2,
                DateTimeProperty::Month,
                t_2.p(),
                span::from_array::<5>(NARROW_LONG_SHORT2_DIGIT_NUMERIC.p())
            )
        );
        ret.push_back_move_2(t_3.p());
    }
    ret.push_back_move_2(Ptr::to(
        &mut rt::scoped(PatternItem::new(
            BIT_FIELD_SHIFT_4,
            DateTimeProperty::Day,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(
                    &rt::scoped([
                        PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"dd\0")), Ptr::new(rt::literal(b"2-digit\0"))),
                        PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"d\0")), Ptr::new(rt::literal(b"numeric\0"))),
                    ])
                    .0,
                )))
                .0,
            ),
            span::from_array::<2>(_2_DIGIT_NUMERIC.p()),
        ))
        .0,
    ));
    {
        rt::temp!(t, [PatternMap; 6]);
        let a = t.p().cast::<PatternMap>();
        *a.m() = PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"BBBBB\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a.add(1).m() = PatternMap::new::<6, 7>(Ptr::new(rt::literal(b"bbbbb\0")), Ptr::new(rt::literal(b"narrow\0")));
        *a.add(2).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"BBBB\0")), Ptr::new(rt::literal(b"long\0")));
        *a.add(3).m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"bbbb\0")), Ptr::new(rt::literal(b"long\0")));
        *a.add(4).m() = PatternMap::new::<2, 6>(Ptr::new(rt::literal(b"B\0")), Ptr::new(rt::literal(b"short\0")));
        *a.add(5).m() = PatternMap::new::<2, 6>(Ptr::new(rt::literal(b"b\0")), Ptr::new(rt::literal(b"short\0")));
        rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.live().raw())));
        rt::scoped!(
            PatternItem,
            t_3 = PatternItem::new(
                BIT_FIELD_SHIFT_5,
                DateTimeProperty::DayPeriod,
                t_2.p(),
                span::from_array::<3>(NARROW_LONG_SHORT.p())
            )
        );
        ret.push_back_move_2(t_3.p());
    }
    {
        rt::temp!(t, [PatternMap; 8]);
        let a = t.p().cast::<PatternMap>();
        *a.m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"HH\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(1).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"H\0")), Ptr::new(rt::literal(b"numeric\0")));
        *a.add(2).m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"hh\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(3).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"h\0")), Ptr::new(rt::literal(b"numeric\0")));
        *a.add(4).m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"kk\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(5).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"k\0")), Ptr::new(rt::literal(b"numeric\0")));
        *a.add(6).m() = PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"KK\0")), Ptr::new(rt::literal(b"2-digit\0")));
        *a.add(7).m() = PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"K\0")), Ptr::new(rt::literal(b"numeric\0")));
        rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.live().raw())));
        rt::scoped!(
            PatternItem,
            t_3 = PatternItem::new(
                BIT_FIELD_SHIFT_6,
                DateTimeProperty::Hour,
                t_2.p(),
                span::from_array::<2>(_2_DIGIT_NUMERIC.p())
            )
        );
        ret.push_back_move_2(t_3.p());
    }
    ret.push_back_move_2(Ptr::to(
        &mut rt::scoped(PatternItem::new(
            BIT_FIELD_SHIFT_7,
            DateTimeProperty::Minute,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(
                    &rt::scoped([
                        PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"mm\0")), Ptr::new(rt::literal(b"2-digit\0"))),
                        PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"m\0")), Ptr::new(rt::literal(b"numeric\0"))),
                    ])
                    .0,
                )))
                .0,
            ),
            span::from_array::<2>(_2_DIGIT_NUMERIC.p()),
        ))
        .0,
    ));
    ret.push_back_move_2(Ptr::to(
        &mut rt::scoped(PatternItem::new(
            BIT_FIELD_SHIFT_8,
            DateTimeProperty::Second,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(
                    &rt::scoped([
                        PatternMap::new::<3, 8>(Ptr::new(rt::literal(b"ss\0")), Ptr::new(rt::literal(b"2-digit\0"))),
                        PatternMap::new::<2, 8>(Ptr::new(rt::literal(b"s\0")), Ptr::new(rt::literal(b"numeric\0"))),
                    ])
                    .0,
                )))
                .0,
            ),
            span::from_array::<2>(_2_DIGIT_NUMERIC.p()),
        ))
        .0,
    ));
    {
        rt::temp!(t, [PatternMap; 6]);
        let a = t.p().cast::<PatternMap>();
        *a.m() = PatternMap::new::<5, 5>(Ptr::new(rt::literal(b"zzzz\0")), Ptr::new(rt::literal(b"long\0")));
        *a.add(1).m() = PatternMap::new::<2, 6>(Ptr::new(rt::literal(b"z\0")), Ptr::new(rt::literal(b"short\0")));
        *a.add(2).m() =
            PatternMap::new::<5, 11>(Ptr::new(rt::literal(b"OOOO\0")), Ptr::new(rt::literal(b"longOffset\0")));
        *a.add(3).m() =
            PatternMap::new::<2, 12>(Ptr::new(rt::literal(b"O\0")), Ptr::new(rt::literal(b"shortOffset\0")));
        *a.add(4).m() =
            PatternMap::new::<5, 12>(Ptr::new(rt::literal(b"vvvv\0")), Ptr::new(rt::literal(b"longGeneric\0")));
        *a.add(5).m() =
            PatternMap::new::<2, 13>(Ptr::new(rt::literal(b"v\0")), Ptr::new(rt::literal(b"shortGeneric\0")));
        rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.live().raw())));
        rt::scoped!(
            PatternItem,
            t_3 = PatternItem::new(
                BIT_FIELD_SHIFT_9,
                DateTimeProperty::TimeZoneName,
                t_2.p(),
                span::from_array::<6>(BUILD_PATTERN_ITEMS_TIMEZONE.p())
            )
        );
        ret.push_back_move_2(t_3.p());
    }
    core::mem::forget(_items);
}

pub static NARROW_LONG_SHORT: rt::Const<array<string_view, 3>> = rt::Const::new(array::<string_view, 3> {
    __elems: [string_view::of(c"narrow"), string_view::of(c"long"), string_view::of(c"short")],
});

pub static NARROW_LONG_SHORT2_DIGIT_NUMERIC: rt::Const<array<string_view, 5>> =
    rt::Const::new(array::<string_view, 5> {
        __elems: [
            string_view::of(c"narrow"),
            string_view::of(c"long"),
            string_view::of(c"short"),
            string_view::of(c"2-digit"),
            string_view::of(c"numeric"),
        ],
    });

pub static BUILD_PATTERN_ITEMS_TIMEZONE: rt::Const<array<string_view, 6>> = rt::Const::new(array::<string_view, 6> {
    __elems: [
        string_view::of(c"long"),
        string_view::of(c"short"),
        string_view::of(c"longOffset"),
        string_view::of(c"shortOffset"),
        string_view::of(c"longGeneric"),
        string_view::of(c"shortGeneric"),
    ],
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItems {
    pub vptr: Ptr<rt::Table>,
    pub data: vector<PatternItem, allocator<PatternItem>>,
}

impl PatternItems {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: Ptr::new(rt::table!(PATTERN_ITEMS_VTABLE)),
            data: rt::room!(vector<PatternItem, allocator<PatternItem>>),
        };
        build_pattern_items(this.data.p());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_ITEMS_VTABLE));
        self.data.destroy_2();
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<vector<PatternItem, allocator<PatternItem>>> { self.data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternItemsVtable {
    pub destroy: unsafe fn(*mut PatternItems),
    pub delete: unsafe fn(*mut PatternItems),
}

pub static PATTERN_ITEMS_VTABLE: rt::Const<(rt::VTable<PatternItemsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PatternItemsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(PatternItems as v8_maybe::New: new() -> Self = Self::new);

pub unsafe fn get_pattern_items() -> Ptr<vector<PatternItem, allocator<PatternItem>>> {
    GET_PATTERN_ITEMS_ITEMS.p().pointer::<32>().get()
}

pub static GET_PATTERN_ITEMS_ITEMS: rt::Global<LazyInstanceImpl<PatternItems, DefaultConstructTrait<PatternItems>>> =
    rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternData {
    pub vptr: Ptr<rt::Table>,
    pub bit_shift: i32,
    pub property: DateTimeProperty,
    /// std::less<> is a transparent comparator which allows us to compare
    /// against std::string_views
    pub map: MapStringConst,
    pub allowed_values: span<string_view>,
}

impl PatternData {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_DATA_VTABLE));
        self.m().bit_shift = other.bit_shift;
        self.m().property = other.property;
        self.map.construct_copy::<unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>(other.map.p());
        self.m().allowed_values = other.allowed_values;
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        shift: i32,
        property: DateTimeProperty,
        pairs: Ptr<vector<PatternMap, allocator<PatternMap>>>,
        allowed_values: span<string_view>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_DATA_VTABLE));
        self.m().bit_shift = shift;
        self.m().property = property;
        self.map.construct();
        self.m().allowed_values = allowed_values;
        for pair in rt::each(pairs.begin_mut().__i, pairs.end_mut().__i) {
            self.map.insert_pair_str(Ptr::to(&mut make_pair_3(pair.value, pair.pattern)));
        }
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<PatternDataVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_DATA_VTABLE));
        self.map.destroy_6();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternDataVtable {
    pub destroy: unsafe fn(*mut PatternData),
    pub delete: unsafe fn(*mut PatternData),
}

impl rt::Destroy for PatternData {
    #[inline(always)]
    unsafe fn destroy(this: *mut PatternData) { PatternData::destroy(&*this) }
}

pub static PATTERN_DATA_VTABLE: rt::Const<(rt::VTable<PatternDataVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PatternDataVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub unsafe fn get_property_string(factory: Ptr<Factory>, property: DateTimeProperty) -> Handle_2<String> {
    match property {
        DateTimeProperty::Weekday => Handle_2::<String>::from_handle(factory.weekday_string()),
        DateTimeProperty::Era => Handle_2::<String>::from_handle(factory.era_string()),
        DateTimeProperty::Year => Handle_2::<String>::from_handle(factory.year_string()),
        DateTimeProperty::Month => Handle_2::<String>::from_handle(factory.month_string()),
        DateTimeProperty::Day => Handle_2::<String>::from_handle(factory.day_string()),
        DateTimeProperty::DayPeriod => Handle_2::<String>::from_handle(factory.day_period_string()),
        DateTimeProperty::Hour => Handle_2::<String>::from_handle(factory.hour_string()),
        DateTimeProperty::Minute => Handle_2::<String>::from_handle(factory.minute_string()),
        DateTimeProperty::Second => Handle_2::<String>::from_handle(factory.second_string()),
        DateTimeProperty::TimeZoneName => Handle_2::<String>::from_handle(factory.time_zone_name_string()),
    }
}

pub unsafe fn create_common_data(ret: Ptr<vector<PatternData, allocator<PatternData>>>, hour_data: Ptr<PatternData>) {
    *ret.m() = vector::new();
    let _build = rt::guard(ret);
    let range = get_pattern_items();
    for item in rt::each(range.begin().__i, range.end().__i) {
        if matches!(item.property, DateTimeProperty::Hour) {
            ret.push_back_copy_2(hour_data);
        } else {
            let bit_shift = item.bit_shift;
            let property = item.property;
            rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t = vector::new_copy_vector(item.pairs.p()));
            rt::object!(t_2 = PatternData::construct(bit_shift, property, t.p(), item.allowed_values));
            ret.push_back_move_2(t_2);
        }
    }
    core::mem::forget(_build);
}

pub unsafe fn create_data(
    ret: Ptr<vector<PatternData, allocator<PatternData>>>,
    digit2: Ptr<[i8; 3]>,
    numeric: Ptr<[i8; 2]>,
) {
    rt::scoped!(
        [PatternMap; 2],
        t = [
            PatternMap::new::<_, 8>(digit2, Ptr::new(rt::literal(b"2-digit\0"))),
            PatternMap::new::<_, 8>(numeric, Ptr::new(rt::literal(b"numeric\0")))
        ]
    );
    rt::scoped!(vector<PatternMap, allocator<PatternMap>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<PatternMap>::of(t.p().raw())));
    rt::object!(
        t_3 = PatternData::construct(
            BIT_FIELD_SHIFT_6,
            DateTimeProperty::Hour,
            t_2.p(),
            span::from_array::<2>(_2_DIGIT_NUMERIC.p())
        )
    );
    create_common_data(ret, t_3);
}

// According to "Date Field Symbol Table" in
// http://userguide.icu-project.org/formatparse/datetime
// Symbol | Meaning              | Example(s)
//   h      hour in am/pm (1~12)    h    7
//                                  hh   07
//   H      hour in day (0~23)      H    0
//                                  HH   00
//   k      hour in day (1~24)      k    24
//                                  kk   24
//   K      hour in am/pm (0~11)    K    0
//                                  KK   00

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pattern {
    pub vptr: Ptr<rt::Table>,
    pub data: vector<PatternData, allocator<PatternData>>,
}

impl Pattern {
    #[inline]
    pub unsafe fn new(d1: Ptr<[i8; 3]>, d2: Ptr<[i8; 2]>) -> Self {
        let mut this = Self {
            vptr: Ptr::new(rt::table!(PATTERN_VTABLE)),
            data: rt::room!(vector<PatternData, allocator<PatternData>>),
        };
        create_data(this.data.p(), d1, d2);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PATTERN_VTABLE));
        self.data.destroy_2();
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<vector<PatternData, allocator<PatternData>>> { self.data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternVtable {
    pub destroy: unsafe fn(*mut Pattern),
    pub delete: unsafe fn(*mut Pattern),
    pub get: unsafe fn(*const Pattern) -> *const vector<PatternData, allocator<PatternData>>,
}

pub static PATTERN_VTABLE: rt::Const<(rt::VTable<PatternVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PatternVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get: |p0| unsafe {
            let p_ = (*p0).get();
            p_.raw() as *const vector<PatternData, allocator<PatternData>>
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H11Trait {
    pub _empty: u8,
}

rt::forward!(H11Trait as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);

impl H11Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        rt::new_at(
            allocated_ptr.cast::<Pattern>(),
            Pattern::new(Ptr::new(rt::literal(b"KK\0")), Ptr::new(rt::literal(b"K\0"))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H12Trait {
    pub _empty: u8,
}

rt::forward!(H12Trait as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);

impl H12Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        rt::new_at(
            allocated_ptr.cast::<Pattern>(),
            Pattern::new(Ptr::new(rt::literal(b"hh\0")), Ptr::new(rt::literal(b"h\0"))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H23Trait {
    pub _empty: u8,
}

rt::forward!(H23Trait as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);

impl H23Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        rt::new_at(
            allocated_ptr.cast::<Pattern>(),
            Pattern::new(Ptr::new(rt::literal(b"HH\0")), Ptr::new(rt::literal(b"H\0"))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct H24Trait {
    pub _empty: u8,
}

rt::forward!(H24Trait as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);

impl H24Trait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        rt::new_at(
            allocated_ptr.cast::<Pattern>(),
            Pattern::new(Ptr::new(rt::literal(b"kk\0")), Ptr::new(rt::literal(b"k\0"))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HDefaultTrait {
    pub _empty: u8,
}

rt::forward!(HDefaultTrait as Construct: construct(allocated_ptr: Ptr<rt::c_void>) = Self::construct);

impl HDefaultTrait {
    #[inline]
    pub unsafe fn construct(allocated_ptr: Ptr<rt::c_void>) {
        rt::new_at(
            allocated_ptr.cast::<Pattern>(),
            Pattern::new(Ptr::new(rt::literal(b"jj\0")), Ptr::new(rt::literal(b"j\0"))),
        );
    }
}

pub unsafe fn get_pattern_data(hour_cycle: HourCycle) -> Ptr<vector<PatternData, allocator<PatternData>>> {
    match hour_cycle {
        HourCycle::H11 => GET_PATTERN_DATA_H11.p().pointer::<32>().get(),
        HourCycle::H12 => GET_PATTERN_DATA_H12.p().pointer::<32>().get(),
        HourCycle::H23 => GET_PATTERN_DATA_H23.p().pointer::<32>().get(),
        HourCycle::H24 => GET_PATTERN_DATA_H24.p().pointer::<32>().get(),
        HourCycle::Undefined => H_DEFAULT.p().pointer::<32>().get(),
    }
}

pub static GET_PATTERN_DATA_H11: rt::Global<LazyInstanceImpl<Pattern, H11Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H12: rt::Global<LazyInstanceImpl<Pattern, H12Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H23: rt::Global<LazyInstanceImpl<Pattern, H23Trait>> = rt::Global::zeroed();

pub static GET_PATTERN_DATA_H24: rt::Global<LazyInstanceImpl<Pattern, H24Trait>> = rt::Global::zeroed();

pub static H_DEFAULT: rt::Global<LazyInstanceImpl<Pattern, HDefaultTrait>> = rt::Global::zeroed();

pub unsafe fn get_gmt_tz_id(ret: Ptr<string>, input: Ptr<string>) {
    rt::scoped!(string, ret_ = string::with_value(c"Etc/GMT".p(), rt::zeroed!(allocator<i8>)));
    match input.length() {
        8 => {
            if *input.index(7) as u8 == b'0' {
                add_copy(ret, ret_.p(), b'0' as i8);
                return;
            }
        }
        9 => {
            if (*input.index(7) as u8 == b'+' || *input.index(7) as u8 == b'-')
                && is_in_range_i8(*input.index(8), b'0' as i8, b'9' as i8)
            {
                {
                    rt::object!(string, t = add_copy(ret_.p(), *input.index(7)));
                    add(ret, t, *input.index(8));
                }
                return;
            }
        }
        10 => {
            if (*input.index(7) as u8 == b'+' || *input.index(7) as u8 == b'-')
                && *input.index(8) as u8 == b'1'
                && is_in_range_i8(*input.index(9), b'0' as i8, b'4' as i8)
            {
                {
                    rt::object!(string, t = add_copy(ret_.p(), *input.index(7)));
                    rt::object!(string, t_2 = add(t, *input.index(8)));
                    add(ret, t_2, *input.index(9));
                }
                return;
            }
        }
        _ => {}
    }
    *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
}

/// Locale independenty version of isalpha for ascii range. This will return
/// false if the ch is alpha but not in ascii range.
pub unsafe fn is_ascii_alpha(ch: i8) -> bool {
    is_in_range_i8(ch, b'A' as i8, b'Z' as i8) || is_in_range_i8(ch, b'a' as i8, b'z' as i8)
}

/// Locale independent toupper for ascii range. This will not return İ (dotted I)
/// for i under Turkish locale while std::toupper may.
pub unsafe fn locale_independent_ascii_to_upper(ch: i8) -> i8 {
    (if is_in_range_i8(ch, b'a' as i8, b'z' as i8) { ch as i32 - b'a' as i32 + b'A' as i32 } else { ch as i32 }) as i8
}

/// Locale independent tolower for ascii range.
pub unsafe fn locale_independent_ascii_to_lower(ch: i8) -> i8 {
    (if is_in_range_i8(ch, b'A' as i8, b'Z' as i8) { ch as i32 - b'A' as i32 + b'a' as i32 } else { ch as i32 }) as i8
}

/// Returns titlecased location, bueNos_airES -> Buenos_Aires
/// or ho_cHi_minH -> Ho_Chi_Minh. It is locale-agnostic and only
/// deals with ASCII only characters.
/// 'of', 'au' and 'es' are special-cased and lowercased.
/// ICU's timezone parsing is case sensitive, but ECMAScript is case insensitive
pub unsafe fn to_title_case_timezone_location(ret: Ptr<string>, input: Ptr<string>) {
    rt::scoped!(string, title_cased = string::new());
    let mut word_length: i32 = 0;
    for ch in rt::values(input.begin().__i, input.end().__i) {
        // Convert first char to upper case, the rest to lower case
        if is_ascii_alpha(ch) {
            title_cased.add_assign_i8(if word_length == 0 {
                locale_independent_ascii_to_upper(ch)
            } else {
                locale_independent_ascii_to_lower(ch)
            });
            word_length = word_length.wrapping_add(1);
        } else if ch as u8 == b'_' || ch as u8 == b'-' || ch as u8 == b'/' {
            // Special case Au/Es/Of to be lower case.
            if word_length == 2 {
                let pos = title_cased.length().wrapping_sub(2);
                let substr = title_cased.to_basic_string_view().substr_i8(pos, 2);
                if eq(substr, string_view::of(c"Of"))
                    || eq(substr, string_view::of(c"Es"))
                    || eq(substr, string_view::of(c"Au"))
                {
                    *title_cased.index_mut(pos).m() = locale_independent_ascii_to_lower(*title_cased.index_mut(pos));
                }
            }
            title_cased.add_assign_i8(ch);
            word_length = 0;
        } else {
            // Invalid input
            *ret.m() = string::new();
            return;
        }
    }
    *ret.m() = string::new_move(title_cased.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialTimeZoneMap {
    pub map: MapStringBasicStringString,
}

impl SpecialTimeZoneMap {
    #[inline]
    pub unsafe fn construct(&self) {
        self.map.construct();
        self.add(c"America/Argentina/ComodRivadavia".p());
        self.add(c"America/Knox_IN".p());
        self.add(c"Antarctica/DumontDUrville".p());
        self.add(c"Antarctica/McMurdo".p());
        self.add(c"Australia/ACT".p());
        self.add(c"Australia/LHI".p());
        self.add(c"Australia/NSW".p());
        self.add(c"Brazil/DeNoronha".p());
        self.add(c"Chile/EasterIsland".p());
        self.add(c"GB".p());
        self.add(c"GB-Eire".p());
        self.add(c"Mexico/BajaNorte".p());
        self.add(c"Mexico/BajaSur".p());
        self.add(c"NZ".p());
        self.add(c"NZ-CHAT".p());
        self.add(c"W-SU".p());
    }

    #[inline]
    pub unsafe fn find(&self, ret: Ptr<string>, id: Ptr<string>) {
        let it = self.map.find_mut_string_basic_string(id);
        if ne(it, self.map.end_mut_2()) {
            *ret.m() = string::new_copy(it.second.p());
            return;
        }
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn add(&self, mut id: Ptr<i8>) {
        rt::scoped!(string, upper = string::with_value(id, rt::zeroed!(allocator<i8>)));
        transform_i8(upper.begin_mut(), upper.end_mut(), upper.begin_mut(), Some(locale_independent_ascii_to_upper));
        self.map.insert_string_basic_string_2(Ptr::to(
            &mut rt::scoped(pair::<string, string>::with_u1_string_const(upper.p(), id.p())).0,
        ));
    }
}

impl JSDateTimeFormat {
    /// Return the time zone id which match ICU's expectation of title casing
    /// return empty string when error.
    pub unsafe fn canonicalize_time_zone_id(ret: Ptr<string>, input: Ptr<string>) {
        rt::scoped!(string, upper = string::new_copy(input));
        transform_i8(upper.begin_mut(), upper.end_mut(), upper.begin_mut(), Some(locale_independent_ascii_to_upper));
        if upper.length() == 3 {
            if eq_str(upper.p(), c"GMT".p()) {
                *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
                return;
            }
            // For id such as "CET", return upper case.
            *ret.m() = string::new_move(upper.p());
            return;
        } else if upper.length() == 7 && b'0' as i8 <= *upper.index_mut(3) && *upper.index_mut(3) <= b'9' as i8 {
            // For id such as "CST6CDT", return upper case.
            *ret.m() = string::new_move(upper.p());
            return;
        } else if upper.length() > 3 {
            if rt::memcmp(upper.c_str().cast::<rt::c_void>(), c"ETC".p().cast::<rt::c_void>(), 3usize) == 0 {
                if eq_str(upper.p(), c"ETC/UTC".p())
                    || eq_str(upper.p(), c"ETC/GMT".p())
                    || eq_str(upper.p(), c"ETC/UCT".p())
                {
                    *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
                if strncmp(upper.c_str().raw(), c"ETC/GMT".as_ptr(), 7) == 0 {
                    get_gmt_tz_id(ret, input);
                    return;
                }
            } else if rt::memcmp(upper.c_str().cast::<rt::c_void>(), c"GMT".p().cast::<rt::c_void>(), 3usize) == 0 {
                if eq_str(upper.p(), c"GMT0".p()) || eq_str(upper.p(), c"GMT+0".p()) || eq_str(upper.p(), c"GMT-0".p())
                {
                    *ret.m() = string::with_value(c"UTC".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
            } else if rt::memcmp(upper.c_str().cast::<rt::c_void>(), c"US/".p().cast::<rt::c_void>(), 3usize) == 0 {
                to_title_case_timezone_location(ret, input);
                let _title = rt::guard(ret);
                if ret.length() >= 2 {
                    // Change "Us/" to "US/"
                    *ret.index_mut(1).m() = b'S' as i8;
                }
                core::mem::forget(_title);
                return;
            } else if strncmp(upper.c_str().raw(), c"SYSTEMV/".as_ptr(), 8) == 0 {
                upper.replace_value(0, 8, c"SystemV/".p());
                *ret.m() = string::new_move(upper.p());
                return;
            }
        }
        // We expect only _, '-' and / beside ASCII letters.

        rt::object!(string, mut special_case = SPECIAL_TIME_ZONE_MAP.p().pointer::<24>().find(upper.p()));
        if !special_case.empty() {
            *ret.m() = string::new_move(special_case.p());
            return;
        }
        to_title_case_timezone_location(ret, input);
    }
}

// We expect only _, '-' and / beside ASCII letters.

pub static SPECIAL_TIME_ZONE_MAP: rt::Global<
    LazyInstanceImpl<SpecialTimeZoneMap, DefaultConstructTrait<SpecialTimeZoneMap>>,
> = rt::Global::zeroed();

pub unsafe fn date_time_style_as_string(isolate: Ptr<Isolate>, style: DateTimeStyle) -> DirectHandle<String> {
    match style {
        DateTimeStyle::Full => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().full_string()),
        DateTimeStyle::Long => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().long_string()),
        DateTimeStyle::Medium => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().medium_string())
        }
        DateTimeStyle::Short => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().short_string())
        }
        DateTimeStyle::Undefined => unreachable!(),
    }
}

pub unsafe fn fractional_second_digits_from_pattern(pattern: Ptr<string>) -> i32 {
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < pattern.length() && result < 3 {
        if *pattern.index(i) as u8 == b'S' {
            result += 1;
        }
        i += 1;
    }
    result
}

impl JSDateTimeFormat {
    pub unsafe fn time_zone_id(isolate: Ptr<Isolate>, tz: Ptr<TimeZone>) -> DirectHandle<Object, Handle<Object>> {
        let factory = isolate.factory();
        rt::object!(time_zone = UnicodeString::construct());
        tz.get_id(time_zone);
        rt::object!(canonical_time_zone = UnicodeString::construct());
        if (*time_zone).eq(Ptr::new((const { &rt::utf16::<4>("GMT") }).as_ptr() as *mut [u16; 4])) {
            canonical_time_zone.assign(Ptr::new((const { &rt::utf16::<7>("+00:00") }).as_ptr() as *mut [u16; 7]));
        } else {
            let mut status = U_ZERO_ERROR;
            get_canonical_id(time_zone.raw(), canonical_time_zone.raw(), status.p().raw());
            if u_failure(status) != 0 {
                // When the time_zone is neither a known system time zone ID nor a
                // valid custom time zone ID, the status is a failure.
                return DirectHandle::from_handle_undefined(factory.undefined_value());
            }
        }
        let mut timezone_value = <DirectHandle<String>>::new();
        if !Intl::time_zone_id_to_string_isolate(isolate, canonical_time_zone)
            .to_direct_handle_direct_handle_ptr(timezone_value.p())
        {
            rt::dcheck!(isolate.has_exception());
            return DirectHandle::<Object, Handle<Object>>::new();
        }
        DirectHandle::from_direct_handle(timezone_value)
    }
}

pub unsafe fn get_calendar(isolate: Ptr<Isolate>, simple_date_format: Ptr<SimpleDateFormat>) -> DirectHandle<String> {
    // getType() returns legacy calendar type name instead of LDML/BCP47 calendar
    // key values. intl.js maps them to BCP47 values for key "ca".
    // TODO(jshin): Consider doing it here, instead.
    let object = Ptr::new(((*simple_date_format.cast::<Ptr<DateFormatVtable>>()).get_calendar)(
        simple_date_format.raw() as *const DateFormat,
    ));
    rt::scoped!(
        string,
        calendar_str = string::with_value(
            Ptr::new(((*object.cast::<Ptr<CalendarVtable>>()).get_type)(object.raw())),
            rt::zeroed!(allocator<i8>)
        )
    );
    // Maps ICU calendar names to LDML/BCP47 types for key 'ca'.
    // See typeMap section in third_party/icu/source/data/misc/keyTypeData.txt
    // and
    // http://www.unicode.org/repos/cldr/tags/latest/common/bcp47/calendar.xml
    if eq_str(calendar_str.p(), c"gregorian".p()) {
        calendar_str.assign_str_2(c"gregory".p());
    } else if eq_str(calendar_str.p(), c"ethiopic-amete-alem".p()) {
        calendar_str.assign_str_2(c"ethioaa".p());
    }
    DirectHandle::from_handle(
        isolate.factory().new_string_from_ascii_checked(calendar_str.c_str(), AllocationType::Young),
    )
}

pub unsafe fn get_time_zone(
    isolate: Ptr<Isolate>,
    simple_date_format: Ptr<SimpleDateFormat>,
) -> DirectHandle<Object, Handle<Object>> {
    JSDateTimeFormat::time_zone_id(
        isolate,
        Ptr::new(imports::get_time_zone(((*simple_date_format.cast::<Ptr<DateFormatVtable>>()).get_calendar)(
            simple_date_format.raw() as *const DateFormat,
        ))),
    )
}

impl JSDateTimeFormat {
    pub unsafe fn calendar(isolate: Ptr<Isolate>, date_time_format: DirectHandle<Self>) -> DirectHandle<String> {
        get_calendar(
            isolate,
            (*Ptr::to(&mut rt::scoped(date_time_format.icu_simple_date_format().ptr_simple_date_format()).0)).deref(),
        )
    }

    pub unsafe fn time_zone(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
    ) -> DirectHandle<Object, Handle<Object>> {
        get_time_zone(
            isolate,
            (*Ptr::to(&mut rt::scoped(date_time_format.icu_simple_date_format().ptr_simple_date_format()).0)).deref(),
        )
    }

    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub unsafe fn resolved_options(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSObject> {
        let factory = isolate.factory();
        // 4. Let options be ! ObjectCreate(%ObjectPrototype%).
        let options = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let locale = <DirectHandle<String>>::with_object(date_time_format.locale(), isolate);
        // DCHECK(!date_time_format->icu_locale().is_null());
        rt::scoped!(ManagedPtr<Locale>, icu_locale = date_time_format.icu_locale().ptr_locale());
        // DCHECK_NOT_NULL(icu_locale);
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            icu_simple_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
        );
        let timezone = Self::time_zone(isolate, date_time_format);
        // Ugly hack. ICU doesn't expose numbering system in any way, so we have
        // to assume that for given locale NumberingSystem constructor produces the
        // same digits as NumberFormat/Calendar would.
        // Tracked by https://unicode-org.atlassian.net/browse/ICU-13431
        rt::object!(string, numbering_system = Intl::get_numbering_system(icu_locale.deref()));
        rt::object!(pattern_unicode = UnicodeString::construct());
        let object = icu_simple_date_format.arrow();
        ((*object.cast::<Ptr<SimpleDateFormatVtable>>()).to_pattern)(object.raw(), pattern_unicode.raw());
        rt::scoped!(string, pattern = string::new());
        pattern_unicode.to_utf8_string(pattern.p());
        // 5. For each row of Table 6, except the header row, in table order, do
        // Table 6: Resolved Options of date_time_format Instances
        //  Internal Slot          Property
        //    [[Locale]]           "locale"
        //    [[Calendar]]         "calendar"
        //    [[NumberingSystem]]  "numberingSystem"
        //    [[TimeZone]]         "timeZone"
        //    [[HourCycle]]        "hourCycle"
        //                         "hour12"
        //    [[Weekday]]          "weekday"
        //    [[Era]]              "era"
        //    [[Year]]             "year"
        //    [[Month]]            "month"
        //    [[Day]]              "day"
        //    [[Hour]]             "hour"
        //    [[Minute]]           "minute"
        //    [[Second]]           "second"
        //    [[FractionalSecondDigits]]     "fractionalSecondDigits"
        //    [[TimeZoneName]]     "timeZoneName"
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.locale_string()),
            DirectHandle::from_direct_handle(locale),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_locale.from_just());
        let calendar = Self::calendar(isolate, date_time_format);
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.calendar_string()),
            DirectHandle::from_direct_handle(calendar),
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_calendar.from_just());
        if !numbering_system.empty() {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(factory.numbering_system_string()),
                DirectHandle::from_handle_string(
                    factory.new_string_from_ascii_checked(numbering_system.c_str(), AllocationType::Young),
                ),
                just(ShouldThrow::DontThrow),
            );
            // DCHECK(maybe_create_numbering_system.from_just());
        }
        JSReceiver::create_data_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(options),
            DirectHandle::from_handle_internalized_string(factory.time_zone_string()),
            timezone,
            just(ShouldThrow::DontThrow),
        );
        // DCHECK(maybe_create_time_zone.from_just());
        // 5.b.i. Let hc be dtf.[[HourCycle]].
        let hc = date_time_format.hour_cycle();
        if !matches!(hc, HourCycle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(factory.hour_cycle_string()),
                DirectHandle::from_handle_string(date_time_format.hour_cycle_as_string(isolate)),
                just(ShouldThrow::DontThrow),
            );
            // DCHECK(maybe_create_hour_cycle.from_just());
            match hc {
                //  ii. If hc is "h11" or "h12", let v be true.
                HourCycle::H11 | HourCycle::H12 => {
                    JSReceiver::create_data_property(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(options),
                        DirectHandle::from_handle_internalized_string(factory.hour12_string()),
                        DirectHandle::from_handle_true(factory.true_value()),
                        just(ShouldThrow::DontThrow),
                    );
                    // DCHECK(maybe_create_hour12.from_just());
                }
                // iii. Else if, hc is "h23" or "h24", let v be false.
                HourCycle::H23 | HourCycle::H24 => {
                    JSReceiver::create_data_property(
                        isolate,
                        DirectHandle::from_direct_handle_js_object(options),
                        DirectHandle::from_handle_internalized_string(factory.hour12_string()),
                        DirectHandle::<Object, Handle<Object>>::from_handle_false(factory.false_value()),
                        just(ShouldThrow::DontThrow),
                    );
                    // DCHECK(maybe_create_hour12.from_just());
                }
                // iv. Else, let v be undefined.
                HourCycle::Undefined => {}
            }
        }
        // If dateStyle and timeStyle are undefined, then internal slots
        // listed in "Table 1: Components of date and time formats" will be set
        // in Step 33.f.iii.1 of InitializeDateTimeFormat
        if matches!(date_time_format.date_style(), DateTimeStyle::Undefined)
            && matches!(date_time_format.time_style(), DateTimeStyle::Undefined)
        {
            let range = get_pattern_items();
            for item in rt::each(range.begin().__i, range.end().__i) {
                // fractionalSecondsDigits need to be added before timeZoneName
                if matches!(item.property, DateTimeProperty::TimeZoneName) {
                    let fsd = fractional_second_digits_from_pattern(pattern.p());
                    if fsd > 0 {
                        JSReceiver::create_data_property(
                            isolate,
                            DirectHandle::from_direct_handle_js_object(options),
                            DirectHandle::from_handle_internalized_string(factory.fractional_second_digits_string()),
                            DirectHandle::from_handle_number(factory.new_number_from_int(fsd)),
                            just(ShouldThrow::DontThrow),
                        );
                        // DCHECK(maybe_create_fractional_seconds_digits.from_just());
                    }
                }
                for pair in rt::each(item.pairs.begin().__i, item.pairs.end().__i) {
                    if pattern.find_str(pair.pattern, 0) != usize::MAX {
                        JSReceiver::create_data_property(
                            isolate,
                            DirectHandle::from_direct_handle_js_object(options),
                            DirectHandle::from_handle_string(get_property_string(factory, item.property)),
                            DirectHandle::from_handle_string(
                                factory.new_string_from_ascii_checked(pair.value, AllocationType::Young),
                            ),
                            just(ShouldThrow::DontThrow),
                        );
                        // DCHECK(maybe_create_property.from_just());
                        break;
                    }
                }
            }
        }
        // dateStyle
        if !matches!(date_time_format.date_style(), DateTimeStyle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(factory.date_style_string()),
                DirectHandle::from_direct_handle(date_time_style_as_string(isolate, date_time_format.date_style())),
                just(ShouldThrow::DontThrow),
            );
            // DCHECK(maybe_create_date_style.from_just());
        }
        // timeStyle
        if !matches!(date_time_format.time_style(), DateTimeStyle::Undefined) {
            JSReceiver::create_data_property(
                isolate,
                DirectHandle::from_direct_handle_js_object(options),
                DirectHandle::from_handle_internalized_string(factory.time_style_string()),
                DirectHandle::from_direct_handle(date_time_style_as_string(isolate, date_time_format.time_style())),
                just(ShouldThrow::DontThrow),
            );
            // DCHECK(maybe_create_time_style.from_just());
        }
        MaybeDirectHandle::from_direct_handle(options)
    }
}

/// https://tc39.es/ecma262/#sec-temporal-istemporalobject
pub unsafe fn is_temporal_object(value: DirectHandle<Object, Handle<Object>>) -> bool {
    // 1. If Type(value) is not Object, then
    if !is_js_receiver(value.deref_object()) {
        // a. Return false.
        return false;
    }
    // 2. If value does not have an [[InitializedTemporalDate]],
    // [[InitializedTemporalTime]], [[InitializedTemporalDateTime]],
    // [[InitializedTemporalZonedDateTime]], [[InitializedTemporalYearMonth]],
    // [[InitializedTemporalMonthDay]], or [[InitializedTemporalInstant]] internal
    // slot, then
    if !is_js_temporal_plain_date(value.deref_object())
        && !is_js_temporal_plain_time(value.deref_object())
        && !is_js_temporal_plain_date_time(value.deref_object())
        && !is_js_temporal_zoned_date_time(value.deref_object())
        && !is_js_temporal_plain_year_month(value.deref_object())
        && !is_js_temporal_plain_month_day(value.deref_object())
        && !is_js_temporal_instant(value.deref_object())
    {
        // a. Return false.
        return false;
    }
    // 3. Return true.
    true
}

/// https://tc39.es/ecma262/#sec-temporal-sametemporaltype
pub unsafe fn same_temporal_type(
    x: DirectHandle<Object, Handle<Object>>,
    y: DirectHandle<Object, Handle<Object>>,
) -> bool {
    // 1. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is false,
    // return false.
    if !is_temporal_object(x) {
        return false;
    }
    if !is_temporal_object(y) {
        return false;
    }
    // 2. If x has an [[InitializedTemporalDate]] internal slot and y does not,
    // return false.
    if is_js_temporal_plain_date(x.deref_object()) && !is_js_temporal_plain_date(y.deref_object()) {
        return false;
    }
    // 3. If x has an [[InitializedTemporalTime]] internal slot and y does not,
    // return false.
    if is_js_temporal_plain_time(x.deref_object()) && !is_js_temporal_plain_time(y.deref_object()) {
        return false;
    }
    // 4. If x has an [[InitializedTemporalDateTime]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_date_time(x.deref_object()) && !is_js_temporal_plain_date_time(y.deref_object()) {
        return false;
    }
    // 5. If x has an [[InitializedTemporalZonedDateTime]] internal slot and y
    // does not, return false.
    if is_js_temporal_zoned_date_time(x.deref_object()) && !is_js_temporal_zoned_date_time(y.deref_object()) {
        return false;
    }
    // 6. If x has an [[InitializedTemporalYearMonth]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_year_month(x.deref_object()) && !is_js_temporal_plain_year_month(y.deref_object()) {
        return false;
    }
    // 7. If x has an [[InitializedTemporalMonthDay]] internal slot and y does
    // not, return false.
    if is_js_temporal_plain_month_day(x.deref_object()) && !is_js_temporal_plain_month_day(y.deref_object()) {
        return false;
    }
    // 8. If x has an [[InitializedTemporalInstant]] internal slot and y does not,
    // return false.
    if is_js_temporal_instant(x.deref_object()) && !is_js_temporal_instant(y.deref_object()) {
        return false;
    }
    // 9. Return true.
    true
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PatternKind {
    Date,
    PlainDate,
    PlainDateTime,
    PlainTime,
    PlainYearMonth,
    PlainMonthDay,
    Instant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeValueRecord {
    pub epoch_milliseconds: f64,
    pub kind: PatternKind,
    pub is_plain: bool,
}

pub unsafe fn calendar_equals(kind: AnyCalendarKind, date_time_format: Ptr<SimpleDateFormat>) -> bool {
    let object = Ptr::new(((*date_time_format.cast::<Ptr<DateFormatVtable>>()).get_calendar)(
        date_time_format.raw() as *const DateFormat
    ));
    let other_kind =
        string_view::from_value(Ptr::new(((*object.cast::<Ptr<CalendarVtable>>()).get_type)(object.raw())));
    // Note: some calendars have aliases, and "islamic" encompasses all Islamic
    // calendars
    //
    // We unfortuantely have to string match against ICU4C's values. We could
    // potentially get away with parsing AnyCalendarKind from string, however
    // ICU4C has slightly different calendar name behavior from ICU4X around
    // islamic calendars. This works for now, and perhaps temporal_rs can add
    // a match_icu4c_calendar function to move this logic out of V8.
    match kind.to_any_calendar_kind_value() {
        AnyCalendarKind::BUDDHIST => return eq(other_kind, string_view::of(c"buddhist")),
        AnyCalendarKind::CHINESE => return eq(other_kind, string_view::of(c"chinese")),
        AnyCalendarKind::COPTIC => return eq(other_kind, string_view::of(c"coptic")),
        AnyCalendarKind::DANGI => return eq(other_kind, string_view::of(c"dangi")),
        AnyCalendarKind::ETHIOPIAN => return eq(other_kind, string_view::of(c"ethiopic")),
        AnyCalendarKind::ETHIOPIAN_AMETE_ALEM => {
            return eq(other_kind, string_view::of(c"ethiopic-amete-alem"))
                || eq(other_kind, string_view::of(c"ethioaa"));
        }
        AnyCalendarKind::GREGORIAN => return eq(other_kind, string_view::of(c"gregorian")),
        AnyCalendarKind::HEBREW => return eq(other_kind, string_view::of(c"hebrew")),
        AnyCalendarKind::INDIAN => return eq(other_kind, string_view::of(c"indian")),
        AnyCalendarKind::HIJRI_TABULAR_TYPE_II_FRIDAY => {
            return eq(other_kind, string_view::of(c"islamic-civil"))
                || eq(other_kind, string_view::of(c"islamicc"))
                || eq(other_kind, string_view::of(c"islamic"));
        }
        AnyCalendarKind::HIJRI_TABULAR_TYPE_II_THURSDAY => {
            return eq(other_kind, string_view::of(c"islamic-tbla")) || eq(other_kind, string_view::of(c"islamic"));
        }
        AnyCalendarKind::HIJRI_UMM_AL_QURA => {
            return eq(other_kind, string_view::of(c"islamic-umalqura")) || eq(other_kind, string_view::of(c"islamic"));
        }
        AnyCalendarKind::ISO => return eq(other_kind, string_view::of(c"iso8601")),
        AnyCalendarKind::JAPANESE | AnyCalendarKind::JAPANESE_EXTENDED => {
            return eq(other_kind, string_view::of(c"japanese"));
        }
        AnyCalendarKind::PERSIAN => return eq(other_kind, string_view::of(c"persian")),
        AnyCalendarKind::ROC => return eq(other_kind, string_view::of(c"roc")),
        _ => {}
    }
    // Exhaustive match
    unreachable!()
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalinstant
pub unsafe fn handle_date_time_temporal_instant(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    instant: DirectHandle<JSTemporalInstant>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    // 1. Assert: instant has an [[InitializedTemporalInstant]] internal slot.
    // 2. Let pattern be dateTimeFormat.[[TemporalInstantPattern]].
    // 3. If pattern is null, throw a TypeError exception.

    // 4. Return the Record { [[pattern]]: pattern.[[pattern]], [[rangePatterns]]:
    // pattern.[[rangePatterns]], [[epochNanoseconds]]: instant.[[Nanoseconds]] }.

    let no_gc = DisallowGarbageCollection::new();
    let milliseconds = (*instant.instant().arrow())
        .raw::<{ TypeIdForManagedInstant::VALUE as u32 }>(no_gc)
        .epoch_milliseconds() as f64;
    just(DateTimeValueRecord { epoch_milliseconds: milliseconds, kind: PatternKind::Instant, is_plain: false })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainDate>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Ptr::to(&mut rt::scoped(temporal.wrapped_rust()).0).arrow_mut().calendar().kind();
    let mut throw_mismatch_calendar = !calendar_equals(calendar_kind, icu_date_format.deref());
    throw_mismatch_calendar &= calendar_kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO;
    if throw_mismatch_calendar {
        throw_new_error_4!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    let mut epoch_milliseconds: isize = 0;
    if !temporal.get_epoch_milliseconds_for_utc(isolate).to(epoch_milliseconds.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just(DateTimeValueRecord { epoch_milliseconds: epoch_milliseconds as f64, kind, is_plain: true })
}

pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainDateTime>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Ptr::to(&mut rt::scoped(temporal.wrapped_rust()).0).arrow_mut().calendar().kind();
    let mut throw_mismatch_calendar = !calendar_equals(calendar_kind, icu_date_format.deref());
    throw_mismatch_calendar &= calendar_kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO;
    if throw_mismatch_calendar {
        throw_new_error_4!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    let mut epoch_milliseconds: isize = 0;
    if !temporal.get_epoch_milliseconds_for_utc(isolate).to(epoch_milliseconds.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just(DateTimeValueRecord { epoch_milliseconds: epoch_milliseconds as f64, kind, is_plain: true })
}

pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_month_day(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainMonthDay>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Ptr::to(&mut rt::scoped(temporal.wrapped_rust()).0).arrow_mut().calendar().kind();
    let throw_mismatch_calendar = !calendar_equals(calendar_kind, icu_date_format.deref());
    if throw_mismatch_calendar {
        throw_new_error_4!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    let mut epoch_milliseconds: isize = 0;
    if !temporal.get_epoch_milliseconds_for_utc(isolate).to(epoch_milliseconds.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just(DateTimeValueRecord { epoch_milliseconds: epoch_milliseconds as f64, kind, is_plain: true })
}

pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_time(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainTime>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // Onlt perform this check for calendared types (not Time)
    let mut epoch_milliseconds: isize = 0;
    if !temporal.get_epoch_milliseconds_for_utc(isolate).to(epoch_milliseconds.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just(DateTimeValueRecord { epoch_milliseconds: epoch_milliseconds as f64, kind, is_plain: true })
}

pub unsafe fn handle_date_time_temporal_generic_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    temporal: DirectHandle<JSTemporalPlainYearMonth>,
) -> Maybe<DateTimeValueRecord> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // Onlt perform this check for calendared types (not Time)
    let calendar_kind = Ptr::to(&mut rt::scoped(temporal.wrapped_rust()).0).arrow_mut().calendar().kind();
    let throw_mismatch_calendar = !calendar_equals(calendar_kind, icu_date_format.deref());
    if throw_mismatch_calendar {
        throw_new_error_4!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    let mut epoch_milliseconds: isize = 0;
    if !temporal.get_epoch_milliseconds_for_utc(isolate).to(epoch_milliseconds.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 4. Return Value Format Record { [[Format]]: format, [[EpochNanoseconds]]:
    // epochNs  }.
    just(DateTimeValueRecord { epoch_milliseconds: epoch_milliseconds as f64, kind, is_plain: true })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalyearmonth
pub unsafe fn handle_date_time_temporal_year_month(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_year_month: DirectHandle<JSTemporalPlainYearMonth>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !handle_date_time_temporal_generic_js_temporal_plain_year_month(
        isolate,
        date_time_format,
        PatternKind::PlainYearMonth,
        temporal_year_month,
    )
    .to_ptr(res.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainYearMonthFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainYearMonthFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(date_time_format.date_style(), DateTimeStyle::Undefined)
        && !matches!(date_time_format.time_style(), DateTimeStyle::Undefined)
    {
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_js_temporal_plain_year_month(
                MessageTemplate::InvalidArgumentForTemporal,
                temporal_year_month
            )
        );
    }
    just_copy(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporalmonthday
pub unsafe fn handle_date_time_temporal_month_day(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_month_day: DirectHandle<JSTemporalPlainMonthDay>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !handle_date_time_temporal_generic_js_temporal_plain_month_day(
        isolate,
        date_time_format,
        PatternKind::PlainMonthDay,
        temporal_month_day,
    )
    .to_ptr(res.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainMonthDayFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainMonthDayFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(date_time_format.date_style(), DateTimeStyle::Undefined)
        && !matches!(date_time_format.time_style(), DateTimeStyle::Undefined)
    {
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_js_temporal_plain_month_day(
                MessageTemplate::InvalidArgumentForTemporal,
                temporal_month_day
            )
        );
    }
    just_copy(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldatetime
pub unsafe fn handle_date_time_temporal_date_time(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    date_time: DirectHandle<JSTemporalPlainDateTime>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    handle_date_time_temporal_generic_js_temporal_plain_date_time(
        isolate,
        date_time_format,
        PatternKind::PlainDateTime,
        date_time,
    )
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaldate
pub unsafe fn handle_date_time_temporal_date(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_date: DirectHandle<JSTemporalPlainDate>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !handle_date_time_temporal_generic_js_temporal_plain_date(
        isolate,
        date_time_format,
        PatternKind::PlainDate,
        temporal_date,
    )
    .to_ptr(res.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainDateFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainDateFormat]] is null when dateStyle is undefined and
    // timeStyle is not undefined.
    if matches!(date_time_format.date_style(), DateTimeStyle::Undefined)
        && !matches!(date_time_format.time_style(), DateTimeStyle::Undefined)
    {
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_js_temporal_plain_date(MessageTemplate::InvalidArgumentForTemporal, temporal_date)
        );
    }
    just_copy(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimetemporaltime
pub unsafe fn handle_date_time_temporal_time(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    temporal_time: DirectHandle<JSTemporalPlainTime>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    let mut res = rt::room!(DateTimeValueRecord);
    if !handle_date_time_temporal_generic_js_temporal_plain_time(
        isolate,
        date_time_format,
        PatternKind::PlainTime,
        temporal_time,
    )
    .to_ptr(res.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let format be dateTimeFormat.[[TemporalPlainTimeFormat]].
    // 5. If format is null, throw a TypeError exception.
    // [[TemporalPlainTimeFormat]] is null when timeStyle is undefined and
    // dateStyle is not undefined.
    if !matches!(date_time_format.date_style(), DateTimeStyle::Undefined)
        && matches!(date_time_format.time_style(), DateTimeStyle::Undefined)
    {
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_js_temporal_plain_time(MessageTemplate::InvalidArgumentForTemporal, temporal_time)
        );
    }
    just_copy(res)
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimeothers
pub unsafe fn handle_date_time_others(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    // 1. Assert: ! IsTemporalObject(x) is false.
    rt::dcheck!(!is_temporal_object(x_obj));
    // 2. Let pattern be dateTimeFormat.[[Pattern]].

    // 3. Let rangePatterns be dateTimeFormat.[[RangePatterns]].

    // 4. If x is undefined, then
    let mut x: f64;
    if is_undefined_object(x_obj.deref_object()) {
        // a. Set x to ! Call(%Date.now%, undefined).
        x = JSDate::current_time_value(isolate) as f64;
        // 5. Else,
    } else {
        // a. Set x to ? ToNumber(x).
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_number(x_obj.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        x = Object::number_value_object(x_obj.deref_object());
    }
    // 6. Set x to TimeClip(x).
    // 7. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(x.p()) {
        throw_new_error_4!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    // 8. Let epochNanoseconds be ℤ(x) × 10^6ℤ.

    // 9. Return the Record { [[pattern]]: pattern, [[rangePatterns]]:
    // rangePatterns, [[epochNanoseconds]]: epochNanoseconds }.
    just(DateTimeValueRecord { epoch_milliseconds: x, kind: PatternKind::Date, is_plain: false })
}

/// https://tc39.es/ecma262/#sec-temporal-handledatetimevalue
/// We further transform the returned value in handle_date_time_value
pub unsafe fn handle_date_time_value(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> Maybe<DateTimeValueRecord> {
    if is_temporal_object(x) {
        // a. If x has an [[InitializedTemporalDate]] internal slot, then
        if is_js_temporal_plain_date(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalDate(dateTimeFormat, x).
            return handle_date_time_temporal_date(
                isolate,
                date_time_format,
                cast::<JSTemporalPlainDate, Object, _, _>(x),
                method_name,
            );
        }
        // b. If x has an [[InitializedTemporalYearMonth]] internal slot, then
        if is_js_temporal_plain_year_month(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalYearMonth(dateTimeFormat, x).
            return handle_date_time_temporal_year_month(
                isolate,
                date_time_format,
                cast::<JSTemporalPlainYearMonth, Object, _, _>(x),
                method_name,
            );
        }
        // c. If x has an [[InitializedTemporalMonthDay]] internal slot, then
        if is_js_temporal_plain_month_day(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalMonthDay(dateTimeFormat, x).
            return handle_date_time_temporal_month_day(
                isolate,
                date_time_format,
                cast::<JSTemporalPlainMonthDay, Object, _, _>(x),
                method_name,
            );
        }
        // d. If x has an [[InitializedTemporalTime]] internal slot, then
        if is_js_temporal_plain_time(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalTime(dateTimeFormat, x).
            return handle_date_time_temporal_time(
                isolate,
                date_time_format,
                cast::<JSTemporalPlainTime, Object, _, _>(x),
                method_name,
            );
        }
        // e. If x has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalDateTime(dateTimeFormat, x).
            return handle_date_time_temporal_date_time(
                isolate,
                date_time_format,
                cast::<JSTemporalPlainDateTime, Object, _, _>(x),
                method_name,
            );
        }
        // f. If x has an [[InitializedTemporalInstant]] internal slot, then
        if is_js_temporal_instant(x.deref_object()) {
            // i. Return ? HandleDateTimeTemporalInstant(dateTimeFormat, x).
            return handle_date_time_temporal_instant(
                isolate,
                date_time_format,
                cast::<JSTemporalInstant, Object, _, _>(x),
                method_name,
            );
        }
        // h. Throw a TypeError exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidArgumentForTemporal, x)
        );
    }
    // 2. Return ? HandleDateTimeOthers(dateTimeFormat, x).
    handle_date_time_others(isolate, date_time_format, x, method_name)
}

pub unsafe fn equivalent_skeleton_char(in_: u16) -> u16 {
    match in_ {
        76 /* 'L' */ => b'M' as u16,
        104 /* 'h' */ => b'j' as u16,
        72 /* 'H' */ => b'j' as u16,
        107 /* 'k' */ => b'j' as u16,
        75 /* 'K' */ => b'j' as u16,
        79 /* 'O' */ => b'z' as u16,
        118 /* 'v' */ => b'z' as u16,
        114 /* 'r' */ => b'y' as u16,
        85 /* 'U' */ => b'y' as u16,
        _ => 0,
    }
}

/// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
pub unsafe fn adjust_date_time_style_format(
    ret: Ptr<UnicodeString>,
    input: Ptr<UnicodeString>,
    allowed_options: Ptr<SetU16>,
) {
    rt::object!(allowed = SetU16::construct_copy(allowed_options));
    let begin = allowed_options.begin_2();
    let end = allowed_options.end_2();
    while ne_tree_const_iterator(begin, end) {
        let ch = *begin.deref() as i32;
        let mut also = equivalent_skeleton_char(ch as u16);
        if also != 0 {
            allowed.emplace(also.p());
        }
        begin.inc();
    }
    ret.construct();
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < input.length() {
        let ch = input.char_at(i);
        if allowed.count(ch.p()) > 0 {
            ret.append(ch);
        }
        i += 1;
    }
    core::mem::forget(_result);
}

/// This helper function handles Supported fields and Default fields in Table 16
/// ( #table-temporal-patterns ).  It remove all the fields not stated in keep
/// from input, and add the fields in add_default if a skeleton in the same
/// category is in the input, with considering the equivalent.
/// For example, if input is "yyyyMMhm", keep is {y,M,d} and add_default is
/// {y,M,d}, the output will be "yyyyMMd". For example, if input is
/// "yyyyMMhmOOOO", keep is {h,m,s,z,O,v} and add_default is {h,m,s}, then the
/// output will be "hmOOOOs". The meaning of the skeleton letters is stated in
/// UTS35
/// https://www.unicode.org/reports/tr35/tr35-dates.html#table-date-field-symbol-table
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Inherit {
    All,
    Relevant,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EraOp {
    CopyEra,
    IgnoreEra,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HourCycleOp {
    CopyHourCycle,
    IgnoreHourCycle,
}

pub unsafe fn get_date_time_format(
    ret: Ptr<UnicodeString>,
    options: Ptr<UnicodeString>,
    explicit_components_in_options: i32,
    required_options: Ptr<SetU16>,
    defaults_options: Ptr<SetU16>,
    inherit: Inherit,
    era_op: EraOp,
    hour_cycle_op: HourCycleOp,
    defaults_is_zone_date_time: bool,
) {
    rt::object!(format_options = UnicodeString::construct());
    // 11. If inherit is all, then
    if matches!(inherit, Inherit::All) {
        // a. Let formatOptions be a copy of options.
        assign_unicode_string(format_options.raw(), options.raw());
    } else {
        //  a. Let formatOptions be a new Record.
        // b. If required is one of date, year-month, or any, then
        if matches!(era_op, EraOp::CopyEra) {
            //    i. Set formatOptions.[[era]] to options.[[era]].
            let mut i: i32 = 0;
            while i < options.length() {
                let ch = options.char_at(i);
                if ch == b'G' as u16 {
                    format_options.append(ch);
                }
                i += 1;
            }
        }
        // c. If required is time or any, then
        if matches!(hour_cycle_op, HourCycleOp::CopyHourCycle) {
            //    i. Set formatOptions.[[hourCycle]] to options.[[hourCycle]].
            let mut i: i32 = 0;
            while i < options.length() {
                let ch = options.char_at(i);
                if ch == b'h' as u16 || ch == b'H' as u16 || ch == b'k' as u16 || ch == b'K' as u16 {
                    format_options.append(ch);
                }
                i += 1;
            }
        }
    }
    // 13. Let anyPresent be false.
    // 14. For each property name prop of « "weekday", "year", "month", "day",
    // dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" »,
    // do
    //  a. If options.[[<prop>]] is not undefined, set anyPresent to true.
    let any_present =
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(explicit_components_in_options as u32)
            || <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            )
            || <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(
                explicit_components_in_options as u32,
            );
    rt::object!(result = UnicodeString::construct());
    // 15. Let needDefaults be true.
    let mut need_defaults = true;
    rt::object!(to_be_added = SetU16::construct_copy(defaults_options));
    // 16. For each property name prop of requiredOptions, do
    //  a. Let value be options.[[<prop>]].
    //  b. If value is not undefined, then
    let mut last_ch: u16 = 0;
    let mut i: i32 = 0;
    while i < options.length() {
        let ch = options.char_at(i);
        if ne_tree_const_iterator(required_options.find::<__tree_node_2<u16>>(ch.p()), required_options.end_2()) {
            to_be_added.erase_value::<__tree_node_2<u16>>(ch.p());
            let also = equivalent_skeleton_char(ch);
            if also != 0 {
                to_be_added.erase_value::<__tree_node_2<u16>>(also.p());
            }
            //     i. Set formatOptions.[[<prop>]] to value.
            if last_ch != ch {
                let mut found: i32 = -1;
                while {
                    found = format_options.index_of_u16(ch);
                    found
                } >= 0
                {
                    format_options.remove_with_start(found, 1);
                }
            }
            format_options.append(ch);
            //     ii. Set needDefaults to false.
            // The [[era]] option does not suppress defaults.
            if ch != b'G' as u16 {
                need_defaults = false;
            }
        }
        last_ch = ch;
        i += 1;
    }
    // 17. If needDefaults is true, then
    if need_defaults {
        // a. If anyPresent is true and inherit is relevant, return null.
        if any_present && matches!(inherit, Inherit::Relevant) {
            construct_from_str_2(ret.raw(), rt::EMPTY.as_ptr());
            return;
        }
        // b. For each property name prop of defaultOptions, do
        // i. Set formatOptions.[[<prop>]] to "numeric".
        let it = to_be_added.begin_mut_2();
        while ne_tree_const_iterator(it, to_be_added.end_mut_2()) {
            format_options.append(*it.deref());
            it.inc();
        }
        // c. If defaults is zoned-date-time and formatOptions.[[timeZoneName]] is
        // undefined, then
        if defaults_is_zone_date_time
            && (format_options.index_of_i32(b'z' as i32) < 0
                && format_options.index_of_i32(b'O' as i32) < 0
                && format_options.index_of_i32(b'v' as i32) < 0)
        {
            // i. Set formatOptions.[[timeZoneName]] to "short".
            append_i32(format_options.raw(), b'z' as i32);
        }
    }
    construct_move_unicode_string(ret.raw(), format_options.raw());
}

pub unsafe fn explicit_components_set(ret: Ptr<SetU16>, components: i32) {
    ret.construct();
    let _result = rt::guard(ret);
    if <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'E' as u16)));
        ret.insert(Ptr::to(&mut (b'c' as u16)));
    }
    if <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'G' as u16)));
    }
    if <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'y' as u16)));
        ret.insert(Ptr::to(&mut (b'r' as u16)));
        ret.insert(Ptr::to(&mut (b'U' as u16)));
        ret.insert(Ptr::to(&mut (b'G' as u16)));
    }
    if <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'M' as u16)));
        ret.insert(Ptr::to(&mut (b'L' as u16)));
    }
    if <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'd' as u16)));
    }
    if <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'B' as u16)));
        ret.insert(Ptr::to(&mut (b'b' as u16)));
    }
    if <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'H' as u16)));
        ret.insert(Ptr::to(&mut (b'h' as u16)));
        ret.insert(Ptr::to(&mut (b'K' as u16)));
        ret.insert(Ptr::to(&mut (b'k' as u16)));
    }
    if <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'm' as u16)));
    }
    if <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b's' as u16)));
    }
    if <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'z' as u16)));
        ret.insert(Ptr::to(&mut (b'O' as u16)));
        ret.insert(Ptr::to(&mut (b'v' as u16)));
    }
    if <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(components as u32) {
        ret.insert(Ptr::to(&mut (b'S' as u16)));
    }
    core::mem::forget(_result);
}

pub unsafe fn origional_options(
    ret: Ptr<UnicodeString>,
    best_format: Ptr<UnicodeString>,
    explicit_components_in_options: i32,
) {
    rt::object!(SetU16, keep = explicit_components_set(explicit_components_in_options));
    ret.construct();
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    while i < best_format.length() {
        let ch = best_format.char_at(i);
        if ne_tree_const_iterator(keep.find_mut_2(ch.p()), keep.end_mut_2()) {
            ret.append(ch);
        }
        i += 1;
    }
    core::mem::forget(_result);
}

/// This function implement the logic in both
/// adjust_date_time_style_format
/// https://tc39.es/proposal-temporal/#sec-adjustdatetimestyleformat
/// and get_date_time_format
/// https://tc39.es/proposal-temporal/#sec-getdatetimeformat
/// and step 45 and 46 of
/// https://tc39.es/proposal-temporal/#sec-createdatetimeformat
pub unsafe fn get_skeleton_for_pattern_kind(
    ret: Ptr<UnicodeString>,
    best_format: Ptr<UnicodeString>,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) {
    // [[weekday]] skeleton could be one or more 'E' or 'c'.
    // [[era]] skeleton could be one or more 'G'.
    // [[year]] skeleton could be one or more 'y'.
    // [[month]] skeleton could be one or more 'M' or 'L'.
    // [[day]] skeleton could be one or more 'd'.
    // [[hour]] skeleton could be one or more 'h', 'H', 'k', 'K', or 'j'.
    // [[minute]] skeleton could be one or more 'm'.
    // [[second]] skeleton could be one or more 's'.
    // [[dayPeriod]] skeleton could be one or more 'b', 'B' or 'a'.
    // [[fractionalSecondDigits]] skeleton could be one or more 'S'.
    // [[timeZoneName]] skeleton could be one or more 'z', 'O', or 'v'.

    // 47. Set dateTimeFormat.[[DateTimeFormat]] to bestFormat.
    if matches!(kind, PatternKind::Date) {
        construct_copy_unicode_string(ret.raw(), best_format.raw());
        return;
    }
    // 45. If dateStyle is not undefined or timeStyle is not undefined, then
    if !matches!(date_style, DateTimeStyle::Undefined) || !matches!(time_style, DateTimeStyle::Undefined) {
        // f. If dateStyle is not undefined, then
        if !matches!(date_style, DateTimeStyle::Undefined) {
            if matches!(kind, PatternKind::PlainDate) {
                // i. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]] »).
                // Allowed options:  [[weekday]], [[era]], [[year]], [[month]],
                // [[day]]
                {
                    let mut t = rt::room!([u16; 9]);
                    rt::object!(
                        t_2 = SetU16::construct_with_il(
                            initializer_list::<u16>::of({
                                t = [
                                    b'E' as u16,
                                    b'c' as u16,
                                    b'G' as u16,
                                    b'y' as u16,
                                    b'r' as u16,
                                    b'U' as u16,
                                    b'M' as u16,
                                    b'L' as u16,
                                    b'd' as u16,
                                ];
                                t.p().raw()
                            }),
                            rt::zeroed!(less<u16>)
                        )
                    );
                    adjust_date_time_style_format(ret, best_format, t_2);
                }
                return;
            }
            // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
            // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
            // [[era]], [[year]], [[month]] »).
            if matches!(kind, PatternKind::PlainYearMonth) {
                // ii. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[era]], [[year]], [[month]] »).
                // Allowed options: [[year]], [[month]]
                {
                    let mut t = rt::room!([u16; 6]);
                    rt::object!(
                        t_2 = SetU16::construct_with_il(
                            initializer_list::<u16>::of({
                                t = [b'G' as u16, b'y' as u16, b'r' as u16, b'U' as u16, b'M' as u16, b'L' as u16];
                                t.p().raw()
                            }),
                            rt::zeroed!(less<u16>)
                        )
                    );
                    adjust_date_time_style_format(ret, best_format, t_2);
                }
                return;
            }
            if matches!(kind, PatternKind::PlainMonthDay) {
                // iii. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[month]], [[day]] »).
                // Allowed options: [[month]] [[day]]
                {
                    let mut t = rt::room!([u16; 3]);
                    rt::object!(
                        t_2 = SetU16::construct_with_il(
                            initializer_list::<u16>::of({
                                t = [b'M' as u16, b'L' as u16, b'd' as u16];
                                t.p().raw()
                            }),
                            rt::zeroed!(less<u16>)
                        )
                    );
                    adjust_date_time_style_format(ret, best_format, t_2);
                }
                return;
            }
        }
        // h. If timeStyle is not undefined, then
        if !matches!(time_style, DateTimeStyle::Undefined) {
            if matches!(kind, PatternKind::PlainTime) {
                // i. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[dayPeriod]], [[hour]], [[minute]], [[second]],
                // [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t = rt::room!([u16; 11]);
                    rt::object!(
                        t_2 = SetU16::construct_with_il(
                            initializer_list::<u16>::of({
                                t = [
                                    b'h' as u16,
                                    b'H' as u16,
                                    b'k' as u16,
                                    b'K' as u16,
                                    b'j' as u16,
                                    b'm' as u16,
                                    b's' as u16,
                                    b'B' as u16,
                                    b'b' as u16,
                                    b'a' as u16,
                                    b'S' as u16,
                                ];
                                t.p().raw()
                            }),
                            rt::zeroed!(less<u16>)
                        )
                    );
                    adjust_date_time_style_format(ret, best_format, t_2);
                }
                return;
            }
        }
        match kind {
            PatternKind::PlainDateTime => {
                // j. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // adjust_date_time_style_format(formats, bestFormat, formatMatcher, «
                // [[weekday]], [[era]], [[year]], [[month]], [[day]], [[dayPeriod]],
                // [[hour]], [[minute]], [[second]], [[fractionalSecondDigits]] »).
                // Allowed options:
                // [[weekday]], [[era]], [[year]], [[month]],
                // [[day]], [[hour]], [[minute]], [[second]], [[dayPeriod]],
                // [[fractionalSecondDigits]]
                {
                    let mut t = rt::room!([u16; 20]);
                    rt::object!(
                        t_2 = SetU16::construct_with_il(
                            initializer_list::<u16>::of({
                                t = [
                                    b'E' as u16,
                                    b'c' as u16,
                                    b'G' as u16,
                                    b'y' as u16,
                                    b'r' as u16,
                                    b'U' as u16,
                                    b'M' as u16,
                                    b'L' as u16,
                                    b'd' as u16,
                                    b'h' as u16,
                                    b'H' as u16,
                                    b'k' as u16,
                                    b'K' as u16,
                                    b'j' as u16,
                                    b'm' as u16,
                                    b's' as u16,
                                    b'B' as u16,
                                    b'b' as u16,
                                    b'a' as u16,
                                    b'S' as u16,
                                ];
                                t.p().raw()
                            }),
                            rt::zeroed!(less<u16>)
                        )
                    );
                    adjust_date_time_style_format(ret, best_format, t_2);
                }
            }
            PatternKind::Instant => {
                // k. Set dateTimeFormat.[[TemporalInstantFormat]] to bestFormat.
                construct_copy_unicode_string(ret.raw(), best_format.raw());
            }
            _ => {
                fatal!(c"unreachable");
            }
        }
    } else {
        rt::object!(UnicodeString, options = origional_options(best_format, explicit_components_in_options));
        // 5. Else,
        //    a. Assert: required is any.
        //    b. Let requiredOptions be « "weekday", "year", "month", "day",
        //    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
        // 10. Else,
        //     a. Assert: defaults is zoned-date-time or all.
        //     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
        //     "second" ».
        match kind {
            PatternKind::PlainDate => {
                // 1. If required is date, then
                // a. Let requiredOptions be « "weekday", "year", "month", "day" ».
                // const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
                // 'L', 'd'}});
                // 6. If defaults is date, then
                //   a. Let defaultOptions be « "year", "month", "day" ».
                // j. Set dateTimeFormat.[[TemporalPlainDateFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, date, date,
                // relevant).
                {
                    rt::object!(t = SetU16::construct_with_il(*REQUIRED_DATE.p(), rt::zeroed!(less<u16>)));
                    rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_DATE.p(), rt::zeroed!(less<u16>)));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t,
                        t_2,
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainYearMonth => {
                // 3. Else if required is year-month, then
                //    a. Let requiredOptions be « "year", "month" ».
                // 8. Else if defaults is year-month, then
                //    a. Let defaultOptions be « "year", "month" ».
                // k. Set dateTimeFormat.[[TemporalPlainYearMonthFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, year-month,
                // year-month, relevant).
                {
                    rt::object!(t = SetU16::construct_with_il(*REQUIRED_YEAR_MONTH.p(), rt::zeroed!(less<u16>)));
                    rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_YEAR_MONTH.p(), rt::zeroed!(less<u16>)));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t,
                        t_2,
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainMonthDay => {
                // 4. Else if required is month-day, then
                //    a. Let requiredOptions be « "month", "day" ».
                // 9. Else if defaults is month-day, then
                //    a. Let defaultOptions be « "month", "day" ».
                // l. Set dateTimeFormat.[[TemporalPlainMonthDayFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, month-day,
                // month-day, relevant).
                {
                    rt::object!(t = SetU16::construct_with_il(*REQUIRED_MONTH_DAY.p(), rt::zeroed!(less<u16>)));
                    rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_MONTH_DAY.p(), rt::zeroed!(less<u16>)));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t,
                        t_2,
                        Inherit::Relevant,
                        EraOp::IgnoreEra,
                        HourCycleOp::IgnoreHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainTime => {
                // 2. Else if required is time, then
                // a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
                // "fractionalSecondDigits" ».
                // 7. Else if defaults is time, then
                //    a. Let defaultOptions be « "hour", "minute", "second" ».
                // m. Set dateTimeFormat.[[TemporalPlainTimeFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, time, time,
                // relevant).
                {
                    rt::object!(t = SetU16::construct_with_il(*REQUIRED_TIME.p(), rt::zeroed!(less<u16>)));
                    rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_TIME.p(), rt::zeroed!(less<u16>)));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t,
                        t_2,
                        Inherit::Relevant,
                        EraOp::IgnoreEra,
                        HourCycleOp::CopyHourCycle,
                        false,
                    );
                }
            }
            PatternKind::PlainDateTime => {
                // n. Set dateTimeFormat.[[TemporalPlainDateTimeFormat]] to
                // get_date_time_format(formats, formatMatcher, formatOptions, any, all,
                // relevant).
                {
                    rt::object!(t = SetU16::construct_with_il(*REQUIRED_ANY.p(), rt::zeroed!(less<u16>)));
                    rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_ALL.p(), rt::zeroed!(less<u16>)));
                    get_date_time_format(
                        ret,
                        options,
                        explicit_components_in_options,
                        t,
                        t_2,
                        Inherit::Relevant,
                        EraOp::CopyEra,
                        HourCycleOp::CopyHourCycle,
                        false,
                    );
                }
            }
            PatternKind::Instant => {
                //  o. If toLocaleStringTimeZone is present, then
                if has_to_locale_string_time_zone {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // get_date_time_format(formats, formatMatcher, formatOptions, any,
                    // zoned-date-time, all).
                    {
                        rt::object!(t = SetU16::construct_with_il(*REQUIRED_ANY.p(), rt::zeroed!(less<u16>)));
                        rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_ALL.p(), rt::zeroed!(less<u16>)));
                        get_date_time_format(
                            ret,
                            options,
                            explicit_components_in_options,
                            t,
                            t_2,
                            Inherit::All,
                            EraOp::CopyEra,
                            HourCycleOp::CopyHourCycle,
                            true,
                        );
                    }
                } else {
                    // i. Set dateTimeFormat.[[TemporalInstantFormat]] to
                    // get_date_time_format(formats, formatMatcher, formatOptions, any, all,
                    // all).
                    {
                        rt::object!(t = SetU16::construct_with_il(*REQUIRED_ANY.p(), rt::zeroed!(less<u16>)));
                        rt::object!(t_2 = SetU16::construct_with_il(*DEFAULTS_ALL.p(), rt::zeroed!(less<u16>)));
                        get_date_time_format(
                            ret,
                            options,
                            explicit_components_in_options,
                            t,
                            t_2,
                            Inherit::All,
                            EraOp::CopyEra,
                            HourCycleOp::CopyHourCycle,
                            false,
                        );
                    }
                }
            }
            _ => {
                fatal!(c"unreachable");
            }
        }
    }
}

/// 5. Else,
///    a. Assert: required is any.
///    b. Let requiredOptions be « "weekday", "year", "month", "day",
///    "dayPeriod", "hour", "minute", "second", "fractionalSecondDigits" ».
pub static REQUIRED_ANY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(REQUIRED_ANY_VALUE.p().raw()));

pub static REQUIRED_ANY_VALUE: rt::Const<[u16; 20]> = rt::Const::new(rt::utf16("EcGyrUMLdhHkKjmsBbaS"));

/// 10. Else,
///     a. Assert: defaults is zoned-date-time or all.
///     b. Let defaultOptions be « "year", "month", "day", "hour", "minute",
///     "second" ».
pub static DEFAULTS_ALL: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(DEFAULTS_ALL_VALUE.p().raw()));

pub static DEFAULTS_ALL_VALUE: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("yMdjms"));

/// 1. If required is date, then
/// a. Let requiredOptions be « "weekday", "year", "month", "day" ».
/// const std::set<char16_t> kRequireddate({{'E', 'c', 'G', 'y', 'M',
/// 'L', 'd'}});
pub static REQUIRED_DATE: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(REQUIRED_DATE_VALUE.p().raw()));

pub static REQUIRED_DATE_VALUE: rt::Const<[u16; 9]> = rt::Const::new(rt::utf16("EcGyrUMLd"));

/// 6. If defaults is date, then
///   a. Let defaultOptions be « "year", "month", "day" ».
pub static DEFAULTS_DATE: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(DEFAULTS_DATE_VALUE.p().raw()));

pub static DEFAULTS_DATE_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("yMd"));

/// 3. Else if required is year-month, then
///    a. Let requiredOptions be « "year", "month" ».
pub static REQUIRED_YEAR_MONTH: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(REQUIRED_YEAR_MONTH_VALUE.p().raw()));

pub static REQUIRED_YEAR_MONTH_VALUE: rt::Const<[u16; 6]> = rt::Const::new(rt::utf16("GyrUML"));

/// 8. Else if defaults is year-month, then
///    a. Let defaultOptions be « "year", "month" ».
pub static DEFAULTS_YEAR_MONTH: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(DEFAULTS_YEAR_MONTH_VALUE.p().raw()));

pub static DEFAULTS_YEAR_MONTH_VALUE: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("yM"));

/// 4. Else if required is month-day, then
///    a. Let requiredOptions be « "month", "day" ».
pub static REQUIRED_MONTH_DAY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(REQUIRED_MONTH_DAY_VALUE.p().raw()));

pub static REQUIRED_MONTH_DAY_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("MLd"));

/// 9. Else if defaults is month-day, then
///    a. Let defaultOptions be « "month", "day" ».
pub static DEFAULTS_MONTH_DAY: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(DEFAULTS_MONTH_DAY_VALUE.p().raw()));

pub static DEFAULTS_MONTH_DAY_VALUE: rt::Const<[u16; 2]> = rt::Const::new(rt::utf16("Md"));

/// 2. Else if required is time, then
/// a. Let requiredOptions be « "dayPeriod", "hour", "minute", "second",
/// "fractionalSecondDigits" ».
pub static REQUIRED_TIME: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(REQUIRED_TIME_VALUE.p().raw()));

pub static REQUIRED_TIME_VALUE: rt::Const<[u16; 11]> = rt::Const::new(rt::utf16("hHkKjmsBbaS"));

/// 7. Else if defaults is time, then
///    a. Let defaultOptions be « "hour", "minute", "second" ».
pub static DEFAULTS_TIME: rt::Const<initializer_list<u16>> =
    rt::Const::new(initializer_list::<u16>::of(DEFAULTS_TIME_VALUE.p().raw()));

pub static DEFAULTS_TIME_VALUE: rt::Const<[u16; 3]> = rt::Const::new(rt::utf16("jms"));

pub unsafe fn skeleton_from_date_format(ret: Ptr<UnicodeString>, icu_date_format: Ptr<SimpleDateFormat>) {
    rt::object!(pattern = UnicodeString::construct());
    assign_unicode_string(
        pattern.raw(),
        ((*icu_date_format.cast::<Ptr<SimpleDateFormatVtable>>()).to_pattern)(icu_date_format.raw(), pattern.raw()),
    );
    let mut status = U_ZERO_ERROR;
    static_get_skeleton(ret.raw(), pattern.raw(), status.p().raw());
    let _skeleton = rt::guard(ret);
    rt::dcheck!(u_success(status) != 0);
    core::mem::forget(_skeleton);
}

pub unsafe fn get_simple_date_time_for_temporal(
    date_format: Ptr<SimpleDateFormat>,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    rt::dcheck!(!matches!(kind, PatternKind::Date));
    rt::object!(UnicodeString, original_skeleton = skeleton_from_date_format(date_format));
    rt::object!(
        UnicodeString,
        skeleton = get_skeleton_for_pattern_kind(
            original_skeleton,
            explicit_components_in_options,
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone
        )
    );
    if skeleton.length() == 0 {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    if (*skeleton).eq_unicode_string(original_skeleton) {
        return unique_ptr::with_ptr(Ptr::new(((*date_format.cast::<Ptr<SimpleDateFormatVtable>>()).clone)(
            date_format.raw(),
        )));
    }
    let mut status = U_ZERO_ERROR;
    let mut result = unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::with_ptr(Ptr::new(
        create_instance_for_skeleton(skeleton.raw(), get_smp_fmt_locale(date_format.raw()), status.p().raw())
            as *mut SimpleDateFormat,
    ));
    let _result = rt::guard(result.p());
    // DCHECK(result);
    rt::dcheck!(u_success(status) != 0);
    let object = result.arrow().cast::<DateFormat>();
    ((*object.cast::<Ptr<DateFormatVtable>>()).set_time_zone)(
        object.raw(),
        ((*date_format.cast::<Ptr<DateFormatVtable>>()).get_time_zone)(date_format.raw() as *const DateFormat),
    );
    core::mem::forget(_result);
    result
}

pub unsafe fn replace_unicode_spaces(ret: Ptr<UnicodeString>, string: Ptr<UnicodeString>) {
    // Revert ICU 72 change that introduced U+202F instead of U+0020
    // to separate time from AM/PM. See https://crbug.com/1414292.
    //
    // Revert ICU 78 change that inroduced U+2009 instead of U+0020
    // to separate date and time in "zh" locales.
    rt::temp!(t, UnicodeString);
    rt::temp!(t_2, UnicodeString);
    rt::temp!(t_3, UnicodeString);
    rt::temp!(t_4, UnicodeString);
    construct_copy_unicode_string(
        ret.raw(),
        string
            .find_and_replace(
                {
                    construct_from_i32(t.p().raw(), 0x202f);
                    t.live()
                },
                {
                    construct_from_i32(t_2.p().raw(), 0x20);
                    t_2.live()
                },
            )
            .find_and_replace(
                {
                    construct_from_i32(t_3.p().raw(), 0x2009);
                    t_3.live()
                },
                {
                    construct_from_i32(t_4.p().raw(), 0x20);
                    t_4.live()
                },
            )
            .raw(),
    );
}

pub unsafe fn call_icu_format(
    ret: Ptr<OptionalUnicodeString>,
    date_format: Ptr<SimpleDateFormat>,
    explicit_components_in_options: i32,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
    is_plain: bool,
    time_in_milliseconds: f64,
    fp_iter: Ptr<FieldPositionIterator>,
    status: Ptr<UErrorCode>,
) {
    if u_failure(*status) != 0 {
        *ret.m() = OptionalUnicodeString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::object!(result = UnicodeString::construct());
    // Use the date_format directly for Date value.
    if matches!(kind, PatternKind::Date) {
        format_with_pos_iter(
            date_format.raw() as *const DateFormat,
            time_in_milliseconds,
            result.raw(),
            fp_iter.raw(),
            status.raw(),
        );
        if u_failure(*status) != 0 {
            *ret.m() = OptionalUnicodeString::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::object!(UnicodeString, t = replace_unicode_spaces(result));
            assign_move_unicode_string(result.raw(), t.raw());
        }
        ret.construct_from_value(result);
        return;
    }
    // For other Temporal objects, lazy generate a SimpleDateFormat for the kind.
    rt::scoped!(unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, pattern = get_simple_date_time_for_temporal(date_format, explicit_components_in_options, kind, date_style, time_style, has_to_locale_string_time_zone));
    if eq_unique_ptr(pattern, Ptr::null()) {
        *ret.m() = OptionalUnicodeString::from_nullopt_t(NULLOPT);
        return;
    }
    let object =
        Ptr::new(((*date_format.cast::<Ptr<DateFormatVtable>>()).get_calendar)(date_format.raw() as *const DateFormat));
    rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, datetime = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(((*object.cast::<Ptr<CalendarVtable>>()).clone)(object.raw()))));
    datetime.set_time(time_in_milliseconds, status);
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(datetime.arrow().raw(), get_gmt());
    }
    let object_2 = pattern.arrow();
    ((*object_2.cast::<Ptr<SimpleDateFormatVtable>>()).format_4)(
        object_2.raw(),
        datetime.deref().raw(),
        result.raw(),
        fp_iter.raw(),
        status.raw(),
    );
    if u_failure(*status) != 0 {
        *ret.m() = OptionalUnicodeString::from_nullopt_t(NULLOPT);
        return;
    }
    {
        rt::object!(UnicodeString, t = replace_unicode_spaces(result));
        assign_move_unicode_string(result.raw(), t.raw());
    }
    ret.construct_from_value(result);
}

/// https://tc39.es/ecma402/#sec-formatdatetime
/// format_date_time( dateTimeFormat, x )
pub unsafe fn format_date_time(
    isolate: Ptr<Isolate>,
    date_format: Ptr<SimpleDateFormat>,
    mut x: f64,
) -> MaybeDirectHandle<String> {
    if !DateCache::try_time_clip(x.p()) {
        throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    rt::object!(result = UnicodeString::construct());
    format(date_format.raw() as *const DateFormat, x, result.raw());
    // DCHECK_NE(v8_flags.icu_datetime_compat_lang, nullptr);
    if strcmp(V8_FLAGS.icu_datetime_compat_lang.to_value().raw(), c"*".as_ptr()) == 0
        || strcmp(
            V8_FLAGS.icu_datetime_compat_lang.to_value().raw(),
            get_language(get_smp_fmt_locale(date_format.raw())),
        ) == 0
    {
        // Revert ICU 72 change that introduced U+202F instead of U+0020
        // to separate time from AM/PM. See https://crbug.com/1414292.
        rt::object!(UnicodeString, t = replace_unicode_spaces(result));
        assign_move_unicode_string(result.raw(), t.raw());
    }
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result))
}

pub unsafe fn format_milliseconds_by_kind_to_string(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object, Handle<Object>>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    let mut status = U_ZERO_ERROR;
    rt::object!(
        OptionalUnicodeString,
        result = call_icu_format(
            icu_date_format.deref(),
            date_time_format.explicit_components_in_options(),
            kind,
            date_time_format.date_style(),
            date_time_format.time_style(),
            date_time_format.has_to_locale_string_time_zone(),
            is_plain,
            x,
            Ptr::null(),
            status.p()
        )
    );
    if u_failure(status) != 0
        || !result.cast::<__optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>>().has_value()
    {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidArgumentForTemporal, value)
        );
    }
    rt::local!(result_unwrapped, UnicodeString);
    construct_move_unicode_string(result_unwrapped.raw(), result.value_move_unicode_string().raw());
    let _result_unwrapped = rt::guard(result_unwrapped);
    MaybeDirectHandle::from_maybe_handle(Intl::to_string(isolate, result_unwrapped))
}

pub unsafe fn format_date_time_with_temporal_support(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<String> {
    let mut record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(record.p(), handle_date_time_value(isolate, date_time_format, x, method_name));
    format_milliseconds_by_kind_to_string(
        isolate,
        date_time_format,
        x,
        record.kind,
        record.is_plain,
        record.epoch_milliseconds,
    )
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-datetime-format-functions
    /// DateTime Format Functions
    pub unsafe fn date_time_format(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
        mut date: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        // 2. Assert: Type(dtf) is Object and dtf has an [[InitializedDateTimeFormat]]
        // internal slot.
        if V8_FLAGS.harmony_temporal.to_value() {
            return format_date_time_with_temporal_support(isolate, date_time_format, date, method_name);
        }
        // 3. If date is not provided or is undefined, then
        let x: f64 = if is_undefined_object(date.deref_object()) {
            // 3.a Let x be Call(%Date_now%, undefined).
            JSDate::current_time_value(isolate) as f64
        } else {
            // 4. Else,
            //    a. Let x be ? ToNumber(date).
            if !Object::to_number_object_direct_handle(isolate, date).to_number(date.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            rt::dcheck!(is_number(date.deref_object()));
            Object::number_value_object(date.deref_object())
        };
        // 5. Return FormatDateTime(dtf, x).
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
        );
        format_date_time(isolate, format.deref(), x)
    }
}

pub unsafe fn convert_to_cache_type(type_: DefaultsOption) -> ICUObjectCacheType {
    match type_ {
        DefaultsOption::Date => ICUObjectCacheType::DefaultSimpleDateFormatForDate,
        DefaultsOption::Time => ICUObjectCacheType::DefaultSimpleDateFormatForTime,
        DefaultsOption::All => ICUObjectCacheType::DefaultSimpleDateFormat,
    }
}

impl JSDateTimeFormat {
    pub unsafe fn to_locale_date_time(
        isolate: Ptr<Isolate>,
        date: DirectHandle<Object, Handle<Object>>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        required: RequiredOption,
        defaults: DefaultsOption,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        let cache_type = convert_to_cache_type(defaults);
        let factory = isolate.factory();
        // 1. Let x be ? thisTimeValue(this value);
        if !is_js_date(date.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_internalized_string(
                    MessageTemplate::MethodInvokedOnWrongType,
                    factory.date_string()
                )
            );
        }
        let x = cast::<JSDate, Object, _, DirectHandle<JSDate>>(date).value();
        // 2. If x is NaN, return "Invalid Date"
        if isnan_f64(x) {
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(factory.invalid_date_string());
        }
        // We only cache the instance when locales is a string/undefined and
        // options is undefined, as that is the only case when the specified
        // side-effects of examining those arguments are unobservable.
        let can_cache = (is_string(locales.deref_object()) || is_undefined_object(locales.deref_object()))
            && is_undefined_object(options.deref_object());
        if can_cache {
            // Both locales and options are undefined, check the cache.
            rt::scoped!(
                shared_ptr<SimpleDateFormat>,
                cached_icu_simple_date_format = static_pointer_cast_u_memory::<SimpleDateFormat>(Ptr::to(
                    &mut rt::scoped(isolate.get_cached_icu_object(cache_type, locales)).0
                ))
            );
            if !eq_value_ptrrtcvoid(cached_icu_simple_date_format, Ptr::null()) {
                return format_date_time(isolate, cached_icu_simple_date_format.deref(), x);
            }
        }
        // 4. Let dateFormat be ? Construct(%DateTimeFormat%, « locales, options »).
        let constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.context().native_context().intl_date_time_format_function(),
            ),
            isolate,
        );
        let mut map = <DirectHandle<Map>>::new();
        if !JSFunction::get_derived_map(isolate, constructor, DirectHandle::from_direct_handle_js_function(constructor))
            .to_direct_handle_direct_handle_ptr(map.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut date_time_format = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            date_time_format.p(),
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                required,
                defaults,
                MaybeDirectHandle::new(),
                method_name
            )
        );
        rt::scoped!(
            ManagedPtr<SimpleDateFormat>,
            format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
        );
        if can_cache {
            isolate.set_icu_object_in_cache(
                cache_type,
                locales,
                shared_ptr::from_shared_ptr(Ptr::to(&mut rt::scoped(format.as_shared_ptr()).0)),
            );
        }
        // 5. Return FormatDateTime(dateFormat, x).
        format_date_time(isolate, format.deref(), x)
    }

    /// Function to support Temporal
    pub unsafe fn temporal_to_locale_string(
        isolate: Ptr<Isolate>,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        required: RequiredOption,
        defaults: DefaultsOption,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        // For Instant and PlainDateTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, ANY, ALL).

        // For PlainDate, PlainMonthDay, and PlainYearMonth:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, DATE, DATE).

        // For PlainTime:
        // 3. Let dateFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%, locales,
        // options, TIME, TIME).
        let constructor = <DirectHandle<JSFunction>>::with_object(
            isolate.context().native_context().intl_date_time_format_function(),
            isolate,
        );
        let map = <DirectHandle<Map>>::from_handle(
            JSFunction::get_derived_map(
                isolate,
                constructor,
                DirectHandle::from_direct_handle_js_function(constructor),
            )
            .to_handle_checked(),
        );
        let mut date_time_format = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            date_time_format.p(),
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                required,
                defaults,
                MaybeDirectHandle::new(),
                method_name
            )
        );
        // 5. Return FormatDateTime(dateFormat, x).
        format_date_time_with_temporal_support(
            isolate,
            date_time_format,
            DirectHandle::from_direct_handle_js_receiver(x),
            method_name,
        )
    }

    pub unsafe fn temporal_zoned_date_time_to_locale_string(
        isolate: Ptr<Isolate>,
        x: DirectHandle<JSReceiver>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        let zdt = cast::<JSTemporalZonedDateTime, JSReceiver, _, DirectHandle<JSTemporalZonedDateTime>>(x);
        // 3. Let dateTimeFormat be ? CreateDateTimeFormat(%Intl.DateTimeFormat%,
        // locales, options, ANY, ALL, zonedDateTime.[[TimeZone]]).
        let constructor = <DirectHandle<JSFunction>>::with_object(
            isolate.context().native_context().intl_date_time_format_function(),
            isolate,
        );
        let map = <DirectHandle<Map>>::from_handle(
            JSFunction::get_derived_map(
                isolate,
                constructor,
                DirectHandle::from_direct_handle_js_function(constructor),
            )
            .to_handle_checked(),
        );
        let mut time_zone = <DirectHandle<String>>::new();
        assign_return_on_exception!(time_zone.p(), JSTemporalZonedDateTime::time_zone_id(isolate, zdt));
        let mut date_time_format = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            date_time_format.p(),
            Self::create_date_time_format(
                isolate,
                map,
                locales,
                options,
                RequiredOption::Any,
                DefaultsOption::All,
                MaybeDirectHandle::from_direct_handle(time_zone),
                method_name
            )
        );
        // 4. If zonedDateTime.[[Calendar]] is not "iso8601" and
        // calendar_equals(zonedDateTime.[[Calendar]], dateTimeFormat.[[Calendar]]) is
        // false, then
        let calendar_kind = Ptr::to(&mut rt::scoped(zdt.wrapped_rust()).0).arrow_mut().calendar().kind();
        if calendar_kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO {
            let no_gc = DisallowGarbageCollection::new();
            let equals = calendar_equals(
                calendar_kind,
                (*date_time_format.icu_simple_date_format().arrow()).raw::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(no_gc),
            );
            if !equals {
                // a. Throw a RangeError exception.
                throw_new_error!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
            }
        }
        // 5. Let instant be
        // ! CreateTemporalInstant(zonedDateTime.[[epoch_nanoseconds]]).
        let mut instant = <DirectHandle<JSTemporalInstant>>::new();
        assign_return_on_exception!(instant.p(), JSTemporalZonedDateTime::to_instant(isolate, zdt));
        // 6. Return ? FormatDateTime(dateTimeFormat, instant).
        format_date_time_with_temporal_support(
            isolate,
            date_time_format,
            DirectHandle::from_direct_handle_js_temporal_instant(instant),
            method_name,
        )
    }

    /// https://tc39.es/ecma402/#sec-unwrapdatetimeformat
    pub unsafe fn unwrap_date_time_format(
        isolate: Ptr<Isolate>,
        format_holder: Handle_2<JSReceiver>,
    ) -> MaybeDirectHandle<Self> {
        let native_context = <DirectHandle<Context>>::with_object(
            <Tagged<Context>>::from_tagged(isolate.context().native_context()),
            isolate,
        );
        let constructor = <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(native_context.intl_date_time_format_function()),
            isolate,
        );
        let mut dtf = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            dtf.p(),
            Intl::legacy_unwrap_receiver(
                isolate,
                DirectHandle::from_handle(format_holder),
                constructor,
                is_js_date_time_format_heap_object(format_holder.deref().base)
            )
        );
        // 2. If Type(dtf) is not Object or dtf does not have an
        //    [[InitializedDateTimeFormat]] internal slot, then
        if !is_js_date_time_format(dtf.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_2_args_js_receiver_handle(
                    MessageTemplate::IncompatibleMethodReceiver,
                    isolate.factory().new_string_from_ascii_checked(c"UnwrapDateTimeFormat".p(), AllocationType::Young),
                    format_holder
                )
            );
        }
        // 3. Return dtf.
        MaybeDirectHandle::from_direct_handle(cast::<Self, Object, _, DirectHandle<Self>>(dtf))
    }
}

/// Convert the input in the form of
/// [+-\u2212]hh:?mm  to the ID acceptable for SimpleTimeZone
/// GMT[+-]hh or GMT[+-]hh:mm or empty
pub unsafe fn get_offset_time_zone(
    ret: Ptr<OptionalStringBasicString>,
    isolate: Ptr<Isolate>,
    mut time_zone: DirectHandle<String>,
) {
    time_zone = String::flatten_isolate_string_direct_handle(isolate, time_zone, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat = time_zone.get_flat_content(no_gc.p()));
    let len = flat.length() as i32;
    if len < 3 {
        // Error
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    rt::scoped!(string, tz = string::with_value(c"GMT".p(), rt::zeroed!(allocator<i8>)));
    match flat.get(0) {
        8722 | 45 /* '-' */ => {
            tz.add_assign_i8(b'-' as i8);
        }
        43 /* '+' */ => {
            tz.add_assign_i8(b'+' as i8);
        }
        _ => {
            // Error
            *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
    }
    // 00 - 23
    let h0 = flat.get(1);
    let h1 = flat.get(2);
    if (h0 >= b'0' as u16 && h0 <= b'1' as u16 && h1 >= b'0' as u16 && h1 <= b'9' as u16)
        || (h0 == b'2' as u16 && h1 >= b'0' as u16 && h1 <= b'3' as u16)
    {
        tz.add_assign_i8(h0 as i8);
        tz.add_assign_i8(h1 as i8);
    } else {
        // Error
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    if len == 3 {
        *ret.m() = OptionalStringBasicString::from_value(tz.p());
        return;
    }
    let mut p: i32 = 3;
    let mut m0 = flat.get(p as u32);
    if m0 == b':' as u16 {
        // Ignore ':'
        p = p.wrapping_add(1);
        if len == p {
            // Error
            *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
        m0 = flat.get(p as u32);
    }
    if len.wrapping_sub(p) != 2 {
        // Error
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
        return;
    }
    let m1 = flat.get(p.wrapping_add(1) as u32);
    if m0 >= b'0' as u16 && m0 <= b'5' as u16 && m1 >= b'0' as u16 && m1 <= b'9' as u16 {
        tz.add_assign_i8(m0 as i8);
        tz.add_assign_i8(m1 as i8);
        *ret.m() = OptionalStringBasicString::from_value(tz.p());
        return;
    }
    // Error
    *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
}

impl JSDateTimeFormat {
    pub unsafe fn create_time_zone(
        isolate: Ptr<Isolate>,
        time_zone_string: DirectHandle<String>,
    ) -> unique_ptr<TimeZone, default_delete<TimeZone>> {
        // Create time zone as specified by the user. We have to re-create time zone
        // since calendar takes ownership.
        rt::object!(OptionalStringBasicString, offset_time_zone = get_offset_time_zone(isolate, time_zone_string));
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&offset_time_zone.base) {
            let mut tz: unique_ptr<TimeZone, default_delete<TimeZone>> = {
                rt::temp!(t, UnicodeString);
                construct_from_str_2(t.p().raw(), offset_time_zone.arrow_mut_2().c_str().raw());
                unique_ptr::<TimeZone, default_delete<TimeZone>>::with_ptr(Ptr::new(create_time_zone(t.live().raw())))
            };
            let _tz = rt::guard(tz.p());
            core::mem::forget(_tz);
            return tz;
        }
        rt::object!(string, time_zone = time_zone_string.to_std_string());
        rt::object!(string, canonicalized = Self::canonicalize_time_zone_id(time_zone));
        if canonicalized.empty() {
            return unique_ptr::new();
        }
        rt::scoped!(unique_ptr<TimeZone, default_delete<TimeZone>>, tz = {
            rt::temp!(t, UnicodeString);
            construct_from_str_2(t.p().raw(), canonicalized.c_str().raw());
            unique_ptr::<TimeZone, default_delete<TimeZone>>::with_ptr(Ptr::new(create_time_zone(t.live().raw())))
        });
        // 18.b If the result of is_valid_time_zone_name(timeZone) is false, then
        // i. Throw a RangeError exception.
        if !Intl::is_valid_time_zone_name(tz.deref()) {
            return unique_ptr::new();
        }
        unique_ptr::new_move(tz.p())
    }
}

pub const MAX_CACHE_SIZE: usize = 9;

pub unsafe fn clear_cache_if_full<T: Copy>(
    map: Ptr<
        SmallMap_3<
            map<
                string,
                unique_ptr<T, default_delete<T>>,
                less<string>,
                allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
            >,
            9,
            equal_to<string>,
            SmallMapDefaultInit<
                map<
                    string,
                    unique_ptr<T, default_delete<T>>,
                    less<string>,
                    allocator<pair<string, unique_ptr<T, default_delete<T>>>>,
                >,
            >,
            string,
            unique_ptr<T, default_delete<T>>,
        >,
    >,
) where
    default_delete<T>: Call<T, (), (), ()>,
{
    if map.size() >= MAX_CACHE_SIZE {
        map.clear();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarCache {
    pub map: SmallMapCalendar,
    pub mutex: Mutex,
}

impl CalendarCache {
    #[inline]
    pub unsafe fn construct(&self) {
        self.map.construct();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn create_calendar(&self, locale: Ptr<Locale>, tz: Ptr<TimeZone>) -> Ptr<Calendar> {
        rt::object!(tz_id = UnicodeString::construct());
        tz.get_id(tz_id);
        rt::scoped!(string, key = string::new());
        tz_id.to_utf8_string(key.p());
        key.add_assign_i8(b':' as i8);
        key.add_assign_2(Ptr::new(get_name(locale.raw())));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.map.find(key.p());
        if !it.eq::<__tree_iterator<ValueTypeCalendar, Ptr<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>>>(self.map.end()) {
            if !tz.is_null() {
                ((*tz.cast::<Ptr<TimeZoneVtable>>()).delete)(tz.raw());
            }
            let object = it.arrow().second.arrow();
            return Ptr::new(((*object.cast::<Ptr<CalendarVtable>>()).clone)(object.raw()));
        }
        // Create a calendar using locale, and apply time zone to it.
        let mut status = U_ZERO_ERROR;
        rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, calendar = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(create_instance_time_zone(tz.raw(), locale.raw(), status.p().raw()))));
        rt::dcheck!(u_success(status) != 0);
        // DCHECK_NOT_NULL(calendar.get());
        let object = calendar.arrow();
        if Ptr::new(((*object.cast::<Ptr<CalendarVtable>>()).get_dynamic_class_id)(object.raw()))
            == Ptr::new(get_static_class_id_2())
            || strcmp(
                ({
                    let object_2 = calendar.arrow();
                    Ptr::new(((*object_2.cast::<Ptr<CalendarVtable>>()).get_type)(object_2.raw()))
                })
                .raw(),
                c"iso8601".as_ptr(),
            ) == 0
        {
            let gc = calendar.get().cast::<GregorianCalendar>();
            status = U_ZERO_ERROR;
            // The beginning of ECMAScript time, namely -(2**53)
            let start_of_time: f64 = -9007199254740992.0;
            set_gregorian_change(gc.raw(), start_of_time, status.p().raw());
            rt::dcheck!(u_success(status) != 0);
        }
        clear_cache_if_full::<Calendar>(self.map.p());
        let calendar_2 = calendar.p();
        self.map.index(key.p()).assign_move::<(), (), ()>(calendar_2);
        let object_2 = self.map.index(key.p()).arrow();
        Ptr::new(((*object_2.cast::<Ptr<CalendarVtable>>()).clone)(object_2.raw()))
    }
}

pub unsafe fn create_calendar(isolate: Ptr<Isolate>, icu_locale: Ptr<Locale>, tz: Ptr<TimeZone>) -> Ptr<Calendar> {
    CALENDAR_CACHE.p().pointer::<312>().create_calendar(icu_locale, tz)
}

pub static CALENDAR_CACHE: rt::Global<LazyInstanceImpl<CalendarCache, DefaultConstructTrait<CalendarCache>>> =
    rt::Global::zeroed();

pub unsafe fn replace_hour_cycle_in_pattern(ret: Ptr<UnicodeString>, pattern: Ptr<UnicodeString>, hc: HourCycle) {
    let replacement: u16 = match hc {
        HourCycle::Undefined => {
            construct_move_unicode_string(ret.raw(), pattern.raw());
            return;
        }
        HourCycle::H11 => b'K' as u16,
        HourCycle::H12 => b'h' as u16,
        HourCycle::H23 => b'H' as u16,
        HourCycle::H24 => b'k' as u16,
    };
    let mut replace = true;
    ret.construct();
    let _result = rt::guard(ret);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < pattern.length() {
        let ch = pattern.char_at(i);
        match ch {
            39 /* '\'' */ => {
                replace = !replace;
                ret.append(ch);
            }
            72 /* 'H' */ | 104 /* 'h' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                // If the previous field is a day, add a space before the hour.
                if replace && last == 100 {
                    append_i32(ret.raw(), b' ' as i32);
                }
                ret.append(if replace { replacement } else { ch });
            }
            _ => {
                ret.append(ch);
            }
        }
        last = ch;
        i += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn create_icu_date_format(
    icu_locale: Ptr<Locale>,
    skeleton: Ptr<UnicodeString>,
    generator: Ptr<DateTimePatternGenerator>,
    hc: HourCycle,
) -> unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    // See https://github.com/tc39/ecma402/issues/225 . The best pattern
    // generation needs to be done in the base locale according to the
    // current spec however odd it may be. See also crbug.com/826549 .
    // This is a temporary work-around to get v8's external behavior to match
    // the current spec, but does not follow the spec provisions mentioned
    // in the above Ecma 402 issue.
    // TODO(jshin): The spec may need to be revised because using the base
    // locale for the pattern match is not quite right. Moreover, what to
    // do with 'related year' part when 'chinese/dangi' calendar is specified
    // has to be discussed. Revisit once the spec is clarified/revised.
    rt::object!(pattern = UnicodeString::construct());
    let mut status = U_ZERO_ERROR;
    {
        rt::temp!(t, UnicodeString);
        get_best_pattern(
            t.p().raw(),
            generator.raw(),
            skeleton.raw(),
            UDATPG_MATCH_HOUR_FIELD_LENGTH,
            status.p().raw(),
        );
        assign_move_unicode_string(pattern.raw(), t.live().raw());
    }
    {
        rt::temp!(t, UnicodeString);
        construct_copy_unicode_string(t.p().raw(), pattern.raw());
        rt::object!(UnicodeString, t_2 = replace_hour_cycle_in_pattern(t.live(), hc));
        assign_move_unicode_string(pattern.raw(), t_2.raw());
    }
    rt::dcheck!(u_success(status) != 0);
    // Make formatter from skeleton. Calendar and numbering system are added
    // to the locale as Unicode extension (if they were specified at all).
    status = U_ZERO_ERROR;
    let p = Ptr::new(operator_new(size_of::<SimpleDateFormat>()) as *mut SimpleDateFormat);
    if !p.is_null() {
        construct_with_pattern_and_locale(p.raw(), pattern.raw(), icu_locale.raw(), status.p().raw());
    }
    rt::scoped!(unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, date_format = unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::with_ptr(p));
    if u_failure(status) != 0 {
        return unique_ptr::new();
    }
    // DCHECK_NOT_NULL(date_format.get());
    unique_ptr::new_move(date_format.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormatCache {
    pub map: SmallMapSimpleDateFormat,
    pub mutex: Mutex,
}

impl DateFormatCache {
    #[inline]
    pub unsafe fn construct(&self) {
        self.map.construct();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn create(
        &self,
        icu_locale: Ptr<Locale>,
        skeleton: Ptr<UnicodeString>,
        generator: Ptr<DateTimePatternGenerator>,
        hc: HourCycle,
    ) -> Ptr<SimpleDateFormat> {
        rt::scoped!(string, key = string::new());
        skeleton.to_utf8_string(key.p());
        key.add_assign_i8(b':' as i8);
        key.add_assign_2(Ptr::new(get_name(icu_locale.raw())));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.map.find(key.p());
        if !it.eq::<__tree_iterator<
            ValueTypeSimpleDateFormat,
            Ptr<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
        >>(self.map.end())
        {
            let object = it.arrow().second.arrow();
            return Ptr::new(((*object.cast::<Ptr<SimpleDateFormatVtable>>()).clone)(object.raw()));
        }
        clear_cache_if_full::<SimpleDateFormat>(self.map.p());
        rt::scoped!(unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, instance = create_icu_date_format(icu_locale, skeleton, generator, hc));
        if eq_unique_ptr(instance, Ptr::null()) {
            return Ptr::null();
        }
        let instance_2 = instance.p();
        self.map.index(key.p()).assign_move::<(), (), ()>(instance_2);
        let object = self.map.index(key.p()).arrow();
        Ptr::new(((*object.cast::<Ptr<SimpleDateFormatVtable>>()).clone)(object.raw()))
    }
}

pub unsafe fn create_icu_date_format_from_cache(
    icu_locale: Ptr<Locale>,
    skeleton: Ptr<UnicodeString>,
    generator: Ptr<DateTimePatternGenerator>,
    hc: HourCycle,
) -> unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    unique_ptr::with_ptr(
        CREATE_ICU_DATE_FORMAT_FROM_CACHE_CACHE.p().pointer::<312>().create(icu_locale, skeleton, generator, hc),
    )
}

pub static CREATE_ICU_DATE_FORMAT_FROM_CACHE_CACHE: rt::Global<
    LazyInstanceImpl<DateFormatCache, DefaultConstructTrait<DateFormatCache>>,
> = rt::Global::zeroed();

/// We treat PatternKind::Date different than other because most of the
/// pre-existing usage are using the formatter with Date() and Temporal is
/// new and not yet adopted by the web yet. We try to optimize the performance
/// and memory usage for the pre-existing code so we cache for it.
/// We may later consider caching Temporal one also if the usage increase.
/// Right now we want to avoid making the constructor more expensive and
/// increasing overhead in the object.
pub unsafe fn lazy_create_date_interval_format(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    kind: PatternKind,
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    has_to_locale_string_time_zone: bool,
) -> unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>> {
    if matches!(kind, PatternKind::Date) {
        let no_gc = DisallowGarbageCollection::new();
        let icu_format =
            (*date_time_format.icu_date_interval_format().arrow()).raw::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(no_gc);
        if !icu_format.is_null() {
            return unique_ptr::with_ptr(Ptr::new(((*icu_format.cast::<Ptr<DateIntervalFormatVtable>>()).clone)(
                icu_format.raw(),
            )));
        }
    }
    let mut status = U_ZERO_ERROR;
    rt::local!(loc, Locale);
    construct_copy(loc.raw(), (*Ptr::to(&mut rt::scoped(date_time_format.icu_locale().ptr_locale()).0)).deref().raw());
    let _loc = rt::guard(loc);
    // We need to pass in the hc to DateIntervalFormat by using Unicode 'hc'
    // extension.
    rt::object!(string, hc_string = to_hour_cycle_string(date_time_format.hour_cycle()));
    if !hc_string.empty() {
        set_unicode_keyword_value(
            loc.raw(),
            rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                rt::local!(v, StringPiece);
                construct_from_str(v.raw(), c"hc".as_ptr());
                *v
            }),
            rt::same_bytes(StringPiece::from_string(hc_string)),
            status.p().raw(),
        );
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_simple_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    rt::local!(skeleton, UnicodeString);
    {
        rt::object!(UnicodeString, t = skeleton_from_date_format(icu_simple_date_format.deref()));
        get_skeleton_for_pattern_kind(
            skeleton,
            t,
            date_time_format.explicit_components_in_options(),
            kind,
            date_style,
            time_style,
            has_to_locale_string_time_zone,
        );
    }
    let _skeleton = rt::guard(skeleton);
    rt::scoped!(unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>, date_interval_format = unique_ptr::<DateIntervalFormat, default_delete<DateIntervalFormat>>::with_ptr(Ptr::new(create_instance_unicode_string(skeleton.raw(), loc.raw(), status.p().raw()))));
    rt::dcheck!(u_success(status) != 0);
    let object = date_interval_format.arrow();
    ((*object.cast::<Ptr<DateIntervalFormatVtable>>()).set_time_zone)(
        object.raw(),
        ({
            let object_2 = icu_simple_date_format.arrow().cast::<DateFormat>();
            Ptr::new(((*object_2.cast::<Ptr<DateFormatVtable>>()).get_time_zone)(object_2.raw()))
        })
        .raw(),
    );
    if !matches!(kind, PatternKind::Date) {
        return unique_ptr::new_move(date_interval_format.p());
    }
    let managed_interval_format = Managed::<DateIntervalFormat>::from(
        isolate,
        0,
        shared_ptr::from_unique_ptr(date_interval_format.p()),
        AllocationType::Young,
    );
    date_time_format
        .set_icu_date_interval_format(managed_interval_format.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let no_gc = DisallowGarbageCollection::new();
    let object_2 = (*managed_interval_format.arrow().arrow().arrow()).raw::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(no_gc);
    unique_ptr::with_ptr(Ptr::new(((*object_2.cast::<Ptr<DateIntervalFormatVtable>>()).clone)(object_2.raw())))
}

pub unsafe fn hour_cycle_from_pattern(pattern: Ptr<UnicodeString>) -> HourCycle {
    let mut in_quote = false;
    for i in 0..pattern.length() {
        let ch = pattern.index(i);
        match ch {
            39 /* '\'' */ => {
                in_quote = !in_quote;
            }
            75 /* 'K' */ => {
                if !in_quote {
                    return HourCycle::H11;
                }
            }
            104 /* 'h' */ => {
                if !in_quote {
                    return HourCycle::H12;
                }
            }
            72 /* 'H' */ => {
                if !in_quote {
                    return HourCycle::H23;
                }
            }
            107 /* 'k' */ => {
                if !in_quote {
                    return HourCycle::H24;
                }
            }
            _ => {}
        }
    }
    HourCycle::Undefined
}

pub unsafe fn date_time_style_to_e_style(style: DateTimeStyle) -> EStyle {
    match style {
        DateTimeStyle::Full => DateFormat::FULL,
        DateTimeStyle::Long => DateFormat::LONG,
        DateTimeStyle::Medium => DateFormat::MEDIUM,
        DateTimeStyle::Short => DateFormat::SHORT,
        DateTimeStyle::Undefined => unreachable!(),
    }
}

pub unsafe fn replace_skeleton(ret: Ptr<UnicodeString>, input: Ptr<UnicodeString>, hc: HourCycle) {
    ret.construct();
    let _result = rt::guard(ret);
    let to: u16 = match hc {
        HourCycle::H11 => b'K' as u16,
        HourCycle::H12 => b'h' as u16,
        HourCycle::H23 => b'H' as u16,
        HourCycle::H24 => b'k' as u16,
        HourCycle::Undefined => unreachable!(),
    };
    let mut i: i32 = 0;
    while i < input.length() {
        match input.index(i) {
            // We need to skip 'a', 'b', 'B' here due to
            // https://unicode-org.atlassian.net/browse/ICU-20437
            97 /* 'a' */ | 98 /* 'b' */ | 66 /* 'B' */ => {
                // ignore
            }
            104 /* 'h' */ | 72 /* 'H' */ | 75 /* 'K' */ | 107 /* 'k' */ => {
                ret.add_assign(to);
            }
            _ => {
                ret.add_assign(input.index(i));
            }
        }
        i += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn date_time_style_pattern(
    date_style: DateTimeStyle,
    time_style: DateTimeStyle,
    icu_locale: Ptr<Locale>,
    hc: HourCycle,
    generator: Ptr<DateTimePatternGenerator>,
) -> unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>> {
    rt::scoped!(unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, result = unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::new());
    if !matches!(date_style, DateTimeStyle::Undefined) {
        if !matches!(time_style, DateTimeStyle::Undefined) {
            result.reset::<(), (), (), ()>(Ptr::new(create_date_time_instance(
                date_time_style_to_e_style(date_style),
                date_time_style_to_e_style(time_style),
                icu_locale.raw(),
            ) as *mut SimpleDateFormat));
        } else {
            result.reset::<(), (), (), ()>(Ptr::new(create_date_instance(
                date_time_style_to_e_style(date_style),
                icu_locale.raw(),
            ) as *mut SimpleDateFormat));
            // For instance without time, we do not need to worry about the hour cycle
            // impact so we can return directly.
            if !eq_unique_ptr(result, Ptr::null()) {
                return unique_ptr::new_move(result.p());
            }
        }
    } else if !matches!(time_style, DateTimeStyle::Undefined) {
        result.reset::<(), (), (), ()>(Ptr::new(create_time_instance(
            date_time_style_to_e_style(time_style),
            icu_locale.raw(),
        ) as *mut SimpleDateFormat));
    } else {
        unreachable!();
    }
    let mut status = U_ZERO_ERROR;
    // Somehow we fail to create the instance.
    if result.get().is_null() {
        // Fallback to the locale without "nu".
        if {
            rt::object!(
                string,
                t = icu_locale.get_unicode_keyword_value(
                    {
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"nu".as_ptr());
                        *v
                    },
                    status.p()
                )
            );
            !t.empty()
        } {
            status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"nu".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                status.p().raw(),
            );
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "hc".
        if {
            rt::object!(
                string,
                t = icu_locale.get_unicode_keyword_value(
                    {
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"hc".as_ptr());
                        *v
                    },
                    status.p()
                )
            );
            !t.empty()
        } {
            status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"hc".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                status.p().raw(),
            );
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        status = U_ZERO_ERROR;
        // Fallback to the locale without "ca".
        if {
            rt::object!(
                string,
                t = icu_locale.get_unicode_keyword_value(
                    {
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"ca".as_ptr());
                        *v
                    },
                    status.p()
                )
            );
            !t.empty()
        } {
            status = U_ZERO_ERROR;
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"ca".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                status.p().raw(),
            );
            return date_time_style_pattern(date_style, time_style, icu_locale, hc, generator);
        }
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    rt::object!(pattern = UnicodeString::construct());
    let object = result.arrow();
    assign_unicode_string(
        pattern.raw(),
        Ptr::new(((*object.cast::<Ptr<SimpleDateFormatVtable>>()).to_pattern)(object.raw(), pattern.raw())).raw(),
    );
    status = U_ZERO_ERROR;
    rt::local!(skeleton, UnicodeString);
    static_get_skeleton(skeleton.raw(), pattern.raw(), status.p().raw());
    let _skeleton = rt::guard(skeleton);
    rt::dcheck!(u_success(status) != 0);
    // If the skeleton match the HourCycle, we just return it.
    if {
        rt::temp!(t, UnicodeString);
        construct_copy_unicode_string(t.p().raw(), pattern.raw());
        hc == hour_cycle_from_pattern(t.live())
    } {
        return unique_ptr::new_move(result.p());
    }
    rt::temp!(t, UnicodeString);
    construct_copy_unicode_string(t.p().raw(), skeleton.raw());
    rt::object!(UnicodeString, t_2 = replace_skeleton(t.live(), hc));
    create_icu_date_format_from_cache(icu_locale, t_2, generator, hc)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimePatternGeneratorCache {
    pub map: SmallMapDateTimePatternGenerator,
    pub mutex: Mutex,
}

impl DateTimePatternGeneratorCache {
    #[inline]
    pub unsafe fn construct(&self) {
        self.map.construct();
        self.mutex.construct();
    }

    /// Return a clone copy that the caller have to free.
    #[inline]
    pub unsafe fn create_generator(&self, isolate: Ptr<Isolate>, locale: Ptr<Locale>) -> Ptr<DateTimePatternGenerator> {
        rt::scoped!(string, key = string::with_value(Ptr::new(get_name(locale.raw())), rt::zeroed!(allocator<i8>)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.map.find(key.p());
        let mut orig: Ptr<DateTimePatternGenerator>;
        if !it.eq::<__tree_iterator<
            ValueTypeDateTimePatternGenerator,
            Ptr<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
        >>(self.map.end())
        {
            // DCHECK(it->second != nullptr);
            orig = it.arrow().second.get();
        } else {
            let mut status = U_ZERO_ERROR;
            orig = Ptr::new(create_instance_3(locale.raw(), status.p().raw()));
            // It may not be an U_MEMORY_ALLOCATION_ERROR.
            // Fallback to use "root".
            if u_failure(status) != 0 {
                status = U_ZERO_ERROR;
                rt::temp!(t, Locale);
                construct_with_language(t.p().raw(), c"root".as_ptr(), ptr::null(), ptr::null(), ptr::null());
                orig = Ptr::new(create_instance_3(t.live().raw(), status.p().raw()));
            }
            if u_success(status) != 0 && !orig.is_null() {
                if V8_FLAGS.intl_date_time_pattern_generator_cache_eviction.to_value() {
                    clear_cache_if_full::<DateTimePatternGenerator>(self.map.p());
                }
                self.map.index(key.p()).reset::<(), (), (), ()>(orig);
            } else {
                rt::dcheck!(status == U_MEMORY_ALLOCATION_ERROR);
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"DateTimePatternGeneratorCache::CreateGenerator".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
        let clone: Ptr<DateTimePatternGenerator> =
            if !orig.is_null() { Ptr::new(clone_3(orig.raw())) } else { Ptr::null() };
        if clone.is_null() {
            V8::fatal_process_out_of_memory(
                isolate,
                c"DateTimePatternGeneratorCache::CreateGenerator".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        clone
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormatMatcherOption {
    BestFit,
    Basic,
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-initializedatetimeformat
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        Self::create_date_time_format(
            isolate,
            map,
            locales,
            input_options,
            RequiredOption::Any,
            DefaultsOption::Date,
            MaybeDirectHandle::new(),
            service,
        )
    }

    pub unsafe fn create_date_time_format(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        locales: DirectHandle<Object, Handle<Object>>,
        input_options: DirectHandle<Object, Handle<Object>>,
        required: RequiredOption,
        defaults: DefaultsOption,
        to_locale_string_time_zone: MaybeDirectHandle<String>,
        service: Ptr<i8>,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        // 1. Let requestedLocales be ? CanonicalizeLocaleList(locales).
        rt::object!(
            Maybe<vector<string, allocator<string>>>,
            maybe_requested_locales = Intl::canonicalize_locale_list(isolate, locales, false)
        );
        if maybe_requested_locales.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        rt::object!(vector<string, allocator<string>>, mut requested_locales = maybe_requested_locales.from_just_string_vector());
        // 2. Let options be ? CoerceOptionsToObject(_options_).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(options.p(), coerce_options_to_object(isolate, input_options, service));
        // 4. Let matcher be ? GetOption(options, "localeMatcher", "string",
        // « "lookup", "best fit" », "best fit").
        // 5. Set opt.[[localeMatcher]] to matcher.
        let maybe_locale_matcher = Intl::get_locale_matcher(isolate, options, service);
        maybe_return!(maybe_locale_matcher, MaybeDirectHandle::<Self>::new());
        let locale_matcher = maybe_locale_matcher.from_just();
        let mut calendar_str = <DirectHandle<String>>::new();
        rt::scoped!(string, numbering_system_str = string::new());
        // 6. Let calendar be ? GetOption(options, "calendar",
        //    "string", undefined, undefined).
        let maybe_calendar = get_string_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().calendar_string()),
            service,
            calendar_str.p(),
        );
        maybe_return!(maybe_calendar, MaybeDirectHandle::<Self>::new());
        // Unfortunately needs to be a std::string because of Intl::is_valid_calendar
        rt::scoped!(string, calendar_stdstr = string::new());
        if maybe_calendar.from_just() {
            {
                rt::object!(string, t = calendar_str.to_std_string());
                calendar_stdstr.assign_move(t);
            }
            rt::local!(default_locale, Locale);
            construct_3(default_locale.raw());
            let _default_locale = rt::guard(default_locale);
            if !Intl::is_well_formed_calendar(calendar_stdstr.to_basic_string_view()) {
                throw_new_error!(
                    isolate,
                    new_range_error_with_2_args_string_direct_handle_internalized_string(
                        MessageTemplate::Invalid,
                        factory.calendar_string(),
                        calendar_str
                    )
                );
            }
        }
        // 8. Let numberingSystem be ? GetOption(options, "numberingSystem",
        //    "string", undefined, undefined).
        let maybe_numbering_system =
            Intl::get_numbering_system_isolate(isolate, options, service, numbering_system_str.p());
        maybe_return!(maybe_numbering_system, MaybeDirectHandle::<Self>::new());
        // 6. Let hour12 be ? GetOption(options, "hour12", "boolean", undefined,
        // undefined).
        let mut hour12 = false;
        let maybe_get_hour12 = get_bool_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(factory.hour12_string()),
            service,
            hour12.p(),
        );
        maybe_return!(maybe_get_hour12, MaybeDirectHandle::<Self>::new());
        // 7. Let hourCycle be ? GetOption(options, "hourCycle", "string", « "h11",
        // "h12", "h23", "h24" », undefined).
        let maybe_hour_cycle = get_hour_cycle(isolate, options, service);
        maybe_return!(maybe_hour_cycle, MaybeDirectHandle::<Self>::new());
        let mut hour_cycle = maybe_hour_cycle.from_just();
        // 8. If hour12 is not undefined, then
        if maybe_get_hour12.from_just() {
            // a. Let hourCycle be null.
            hour_cycle = HourCycle::Undefined;
        }
        // 9. Set opt.[[hc]] to hourCycle.

        // https://tc39.es/ecma402/#sec-intl.datetimeformat-internal-slots
        // The value of the [[RelevantExtensionKeys]] internal slot is
        // « "ca", "nu", "hc" ».

        // 10. Let localeData be %DateTimeFormat%.[[LocaleData]].
        // 11. Let r be ResolveLocale( %DateTimeFormat%.[[AvailableLocales]],
        //     requestedLocales, opt, %date_time_format%.[[RelevantExtensionKeys]],
        //     localeData).
        //
        rt::object!(r = ResolvedLocale::construct());
        if {
            let a = Self::get_available_locales();
            rt::scoped!(
                [string; 3],
                t = [
                    string::with_value(c"nu".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"ca".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"hc".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            rt::object!(
                t_3 = SetStringString::construct_with_il_string(
                    initializer_list::<string>::of(t.p().raw()),
                    rt::zeroed!(less<string>)
                )
            );
            rt::object!(
                Maybe<ResolvedLocale>,
                t_2 = Intl::resolve_locale(isolate, a, requested_locales.p(), locale_matcher, t_3)
            );
            !t_2.to_resolved_locale(r)
        } {
            throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
        }
        rt::local!(icu_locale, Locale);
        construct_copy(icu_locale.raw(), r.icu_locale.p().raw());
        let _icu_locale = rt::guard(icu_locale);
        rt::dcheck!(icu_locale.is_bogus() == 0);
        let mut status = U_ZERO_ERROR;
        if maybe_calendar.from_just() {
            let ca_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"ca\0")));
            if ne(ca_extension_it, r.extensions.end_mut_2())
                && !crate::lib::string::eq(ca_extension_it.second.p(), calendar_stdstr.p())
                && Intl::is_valid_calendar(icu_locale, calendar_stdstr.p())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"ca".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        }
        if maybe_numbering_system.from_just() {
            let nu_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"nu\0")));
            if ne(nu_extension_it, r.extensions.end_mut_2())
                && !crate::lib::string::eq(nu_extension_it.second.p(), numbering_system_str.p())
                && Intl::is_valid_numbering_system(numbering_system_str.p())
            {
                set_unicode_keyword_value(
                    icu_locale.raw(),
                    rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                        rt::local!(v, StringPiece);
                        construct_from_str(v.raw(), c"nu".as_ptr());
                        *v
                    }),
                    rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                    status.p().raw(),
                );
                rt::dcheck!(u_success(status) != 0);
            }
        }
        // Need to keep a copy of icu_locale which not changing "ca", "nu", "hc"
        // by option.
        rt::local!(resolved_locale, Locale);
        construct_copy(resolved_locale.raw(), icu_locale.raw());
        let _resolved_locale = rt::guard(resolved_locale);
        if maybe_calendar.from_just() && Intl::is_valid_calendar(icu_locale, calendar_stdstr.p()) {
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"ca".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_string(calendar_stdstr.p())),
                status.p().raw(),
            );
            rt::dcheck!(u_success(status) != 0);
        }
        if maybe_numbering_system.from_just() && Intl::is_valid_numbering_system(numbering_system_str.p()) {
            set_unicode_keyword_value(
                icu_locale.raw(),
                rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                    rt::local!(v, StringPiece);
                    construct_from_str(v.raw(), c"nu".as_ptr());
                    *v
                }),
                rt::same_bytes(StringPiece::from_string(numbering_system_str.p())),
                status.p().raw(),
            );
            rt::dcheck!(u_success(status) != 0);
        }
        rt::scoped!(unique_ptr<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>, generator = unique_ptr::<DateTimePatternGenerator, default_delete<DateTimePatternGenerator>>::with_ptr(GENERATOR_CACHE.p().pointer::<312>().create_generator(isolate, icu_locale)));
        // 15.let hcDefault be dataLocaleData.[[hourCycle]].
        let hc_default =
            to_hour_cycle_u_date_format_hour_cycle(get_default_hour_cycle(generator.arrow().raw(), status.p().raw()));
        rt::dcheck!(u_success(status) != 0);
        // 16.let hc be r.[[hc]].
        let mut hc = HourCycle::Undefined;
        if matches!(hour_cycle, HourCycle::Undefined) {
            let hc_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"hc\0")));
            if ne(hc_extension_it, r.extensions.end_mut_2()) {
                hc = to_hour_cycle(hc_extension_it.second.p());
            }
        } else {
            hc = hour_cycle;
        }
        // 25. If hour12 is true, then
        if maybe_get_hour12.from_just() {
            if hour12 {
                // a. Let hc be dataLocaleData.[[hourCycle12]].
                hc = default_hour_cycle12(icu_locale, hc_default);
                // 26. Else if hour12 is false, then
            } else {
                // a. Let hc be dataLocaleData.[[hourCycle24]].
                hc = default_hour_cycle24(icu_locale, hc_default);
            }
        } else {
            // 27. Else,
            // a. Assert: hour12 is undefined.
            // b. Let hc be r.[[hc]].
            // c. If hc is null, set hc to dataLocaleData.[[hourCycle]].
            if matches!(hc, HourCycle::Undefined) {
                hc = hc_default;
            }
        }
        // 17. Let timeZone be ? Get(options, "timeZone").
        let mut time_zone_obj = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            time_zone_obj.p(),
            Object::get_property_or_element(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(options),
                DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_string())
            )
        );
        rt::scoped!(unique_ptr<TimeZone, default_delete<TimeZone>>, tz = unique_ptr::<TimeZone, default_delete<TimeZone>>::new());
        // 28. If timeZone is undefined, then
        if is_undefined_object(time_zone_obj.deref_object()) {
            // a. If toLocaleStringTimeZone is present, then
            if !to_locale_string_time_zone.is_empty() {
                //    i. Set timeZone to toLocaleStringTimeZone.
                tz.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Self::create_time_zone(isolate, to_locale_string_time_zone.to_handle_checked())).0,
                ));
                // b. Else
            } else {
                //    i. Set timeZone to SystemTimeZoneIdentifier().
                tz.reset::<(), (), (), ()>(Ptr::new(create_default()));
            }
        } else {
            // a. If toLocaleStringTimeZone is present, throw a TypeError exception.
            if !to_locale_string_time_zone.is_empty() {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_direct_handle(
                        MessageTemplate::InvalidTimeZone,
                        to_locale_string_time_zone.to_handle_checked()
                    )
                );
            }
            // b. Set timeZone to ? ToString(timeZone).
            let mut time_zone = <DirectHandle<String>>::new();
            assign_return_on_exception!(time_zone.p(), Object::to_string_object_direct_handle(isolate, time_zone_obj));
            tz.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(Self::create_time_zone(isolate, time_zone)).0));
        }
        if tz.get().is_null() {
            throw_new_error!(
                isolate,
                new_range_error_with_args_object(MessageTemplate::InvalidTimeZone, time_zone_obj)
            );
        }
        rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, calendar = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(create_calendar(isolate, icu_locale, tz.release())));
        // 18.b If the result of is_valid_time_zone_name(timeZone) is false, then
        // i. Throw a RangeError exception.
        if calendar.get().is_null() {
            throw_new_error!(
                isolate,
                new_range_error_with_args_object(MessageTemplate::InvalidTimeZone, time_zone_obj)
            );
        }
        rt::scoped!(unique_ptr<SimpleDateFormat, default_delete<SimpleDateFormat>>, icu_date_format = unique_ptr::<SimpleDateFormat, default_delete<SimpleDateFormat>>::new());
        // 35. Let hasExplicitFormatComponents be false.
        let mut explicit_format_components: i32 = 0; // The fields which are not undefined.
        // 36. For each row of Table 1, except the header row, do
        let mut has_hour_option = false;
        rt::scoped!(string, skeleton = string::new());
        let range = get_pattern_data(hc);
        for item in rt::each(range.begin().__i, range.end().__i) {
            // Need to read fractionalSecondDigits before reading the timeZoneName
            if matches!(item.property, DateTimeProperty::TimeZoneName) {
                // Let _value_ be ? GetNumberOption(options, "fractionalSecondDigits", 1,
                // 3, *undefined*). The *undefined* is represented by value 0 here.
                let mut fsd: i32 = 0;
                assign_return_on_exception!(
                    fsd.p(),
                    get_number_option(
                        isolate,
                        options,
                        DirectHandle::from_handle_internalized_string(factory.fractional_second_digits_string()),
                        1,
                        3,
                        0
                    )
                );
                if fsd > 0 {
                    explicit_format_components = <BitField<bool, 10, 1>>::update::<
                        { <BitField<bool, 10, 1>>::MASK_BOOL },
                        0,
                        { BIT_FIELD_SHIFT_10 },
                    >(explicit_format_components as u32, true) as i32;
                }
                // Convert fractionalSecondDigits to skeleton.
                let mut i: i32 = 0;
                while i < fsd {
                    skeleton.add_assign_i8(b'S' as i8);
                    i += 1;
                }
            }
            // i. Let prop be the name given in the Property column of the row.
            // ii. Let value be ? GetOption(options, prop, "string", « the strings
            // given in the Values column of the row », undefined).
            //
            // We use the empty string as a sentinel for "undefined" since it won't
            // match anything in the map anyway.
            let mut found_value = string_view::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_4!(
                found_value.p(),
                get_string_option_2_string_views(
                    isolate,
                    options,
                    DirectHandle::from_handle(get_property_string(factory, item.property)),
                    service,
                    item.allowed_values,
                    item.allowed_values,
                    optional_3::from_value(string_view {
                        __data: Ptr::new(rt::EMPTY.as_ptr()),
                        __size: 0,
                        _of: PhantomData
                    })
                )
            );
            if !found_value.empty() {
                // Record which fields are not undefined into explicit_format_components.
                if matches!(item.property, DateTimeProperty::Hour) {
                    has_hour_option = true;
                }
                // iii. Set opt.[[<prop>]] to value.
                skeleton.add_assign(item.map.find_less(found_value.p()).arrow().second.p());
                // e. If value is not undefined, then
                // i. Set hasExplicitFormatComponents to true.
                explicit_format_components |= 1i32.wrapping_shl(item.bit_shift as u32);
            }
        }
        // 29. Let matcher be ? GetOption(options, "formatMatcher", "string", «
        // "basic", "best fit" », "best fit").
        // We implement only best fit algorithm, but still need to check
        // if the formatMatcher values are in range.
        // c. Let matcher be ? GetOption(options, "formatMatcher", "string",
        //     «  "basic", "best fit" », "best fit").
        let maybe_format_matcher = get_string_option_string_view::<FormatMatcherOption>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().format_matcher_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
                string_view::of(c"best fit"),
                string_view::of(c"basic"),
            ])))),
            span::from_array(Ptr::to(&mut array::<FormatMatcherOption, 2> {
                __elems: [FormatMatcherOption::BestFit, FormatMatcherOption::Basic],
            })),
            optional_2::from_value(FormatMatcherOption::BestFit),
        );
        maybe_return!(maybe_format_matcher, MaybeDirectHandle::<Self>::new());
        // TODO(ftang): uncomment the following line and handle format_matcher.
        // FormatMatcherOption format_matcher = maybe_format_matcher.from_just();

        // 32. Let dateStyle be ? GetOption(options, "dateStyle", "string", «
        // "full", "long", "medium", "short" », undefined).
        let maybe_date_style = get_string_option_string_view::<DateTimeStyle>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().date_style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"full"),
                string_view::of(c"long"),
                string_view::of(c"medium"),
                string_view::of(c"short"),
            ])))),
            span::from_array(Ptr::to(&mut array::<DateTimeStyle, 4> {
                __elems: [DateTimeStyle::Full, DateTimeStyle::Long, DateTimeStyle::Medium, DateTimeStyle::Short],
            })),
            optional_2::from_value(DateTimeStyle::Undefined),
        );
        maybe_return!(maybe_date_style, MaybeDirectHandle::<Self>::new());
        // 33. Set dateTimeFormat.[[DateStyle]] to dateStyle.
        let date_style = maybe_date_style.from_just();
        // 34. Let timeStyle be ? GetOption(options, "timeStyle", "string", «
        // "full", "long", "medium", "short" »).
        let maybe_time_style = get_string_option_string_view::<DateTimeStyle>(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().time_style_string()),
            service,
            span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
                string_view::of(c"full"),
                string_view::of(c"long"),
                string_view::of(c"medium"),
                string_view::of(c"short"),
            ])))),
            span::from_array(Ptr::to(&mut array::<DateTimeStyle, 4> {
                __elems: [DateTimeStyle::Full, DateTimeStyle::Long, DateTimeStyle::Medium, DateTimeStyle::Short],
            })),
            optional_2::from_value(DateTimeStyle::Undefined),
        );
        maybe_return!(maybe_time_style, MaybeDirectHandle::<Self>::new());
        // 35. Set dateTimeFormat.[[TimeStyle]] to timeStyle.
        let time_style = maybe_time_style.from_just();
        // 36. If timeStyle is not undefined, then
        let mut date_time_format_hour_cycle = HourCycle::Undefined;
        if !matches!(time_style, DateTimeStyle::Undefined) {
            // a. Set dateTimeFormat.[[HourCycle]] to hc.
            date_time_format_hour_cycle = hc;
        }
        // 37. If dateStyle or timeStyle are not undefined, then
        if !matches!(date_style, DateTimeStyle::Undefined) || !matches!(time_style, DateTimeStyle::Undefined) {
            // a. If hasExplicitFormatComponents is true, then
            if explicit_format_components != 0 {
                // i. Throw a TypeError exception.
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_string_handle_handle(
                        MessageTemplate::Invalid,
                        factory.new_string_from_static_chars::<7>(
                            Ptr::new(rt::literal(b"option\0")),
                            AllocationType::Young
                        ),
                        factory.new_string_from_static_chars::<7>(
                            Ptr::new(rt::literal(b"option\0")),
                            AllocationType::Young
                        )
                    )
                );
            }
            // b. If required is ~date~ and timeStyle is not *undefined*, then
            if matches!(required, RequiredOption::Date) && !matches!(time_style, DateTimeStyle::Undefined) {
                // i. Throw a *TypeError* exception.
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_internalized_string_string(
                        MessageTemplate::Invalid,
                        factory.new_string_from_static_chars::<7>(
                            Ptr::new(rt::literal(b"option\0")),
                            AllocationType::Young
                        ),
                        factory.time_style_string()
                    )
                );
            }
            // c. If required is ~time~ and dateStyle is not *undefined*, then
            if matches!(required, RequiredOption::Time) && !matches!(date_style, DateTimeStyle::Undefined) {
                // i. Throw a *TypeError* exception.
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_internalized_string_string(
                        MessageTemplate::Invalid,
                        factory.new_string_from_static_chars::<7>(
                            Ptr::new(rt::literal(b"option\0")),
                            AllocationType::Young
                        ),
                        factory.date_style_string()
                    )
                );
            }
            // b. Let pattern be DateTimeStylePattern(dateStyle, timeStyle,
            // dataLocaleData, hc).
            isolate.count_usage(UseCounterFeature::DateTimeFormatDateTimeStyle);
            icu_date_format.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(date_time_style_pattern(
                    date_style,
                    time_style,
                    icu_locale,
                    date_time_format_hour_cycle,
                    generator.get(),
                ))
                .0,
            ));
            if icu_date_format.get().is_null() {
                throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
            }
        } else {
            // a. Let needDefaults be *true*.
            let mut need_defaults = true;
            // b. If required is ~date~ or ~any~, then
            if matches!(required, RequiredOption::Date | RequiredOption::Any) {
                // 1. For each property name prop of << *"weekday"*, *"year"*, *"month"*,
                // *"day"* >>, do
                //    1. Let value be formatOptions.[[<prop>]].
                //    1. If value is not *undefined*, let needDefaults be *false*.

                need_defaults &= !<BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
            }
            // c. If required is ~time~ or ~any~, then
            if matches!(required, RequiredOption::Time | RequiredOption::Any) {
                // 1. For each property name prop of &laquo; *"dayPeriod"*, *"hour"*,
                // *"minute"*, *"second"*, *"fractionalSecondDigits"* &raquo;, do
                //    1. Let value be formatOptions.[[&lt;_prop_&gt;]].
                //    1. If value is not *undefined*, let _needDefaults_ be *false*.
                need_defaults &= !<BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
                need_defaults &= !<BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(
                    explicit_format_components as u32,
                );
            }
            // 1. If needDefaults is *true* and _defaults_ is either ~date~ or ~all~,
            // then
            if need_defaults && matches!(defaults, DefaultsOption::Date | DefaultsOption::All) {
                // 1. For each property name prop of <<*"year"*, *"month"*, *"day"* >>, do
                // 1. Set formatOptions.[[<<prop>>]] to *"numeric"*.
                skeleton.add_assign_2(c"yMd".p());
            }
            // 1. If _needDefaults_ is *true* and defaults is either ~time~ or ~all~,
            // then
            if need_defaults && matches!(defaults, DefaultsOption::Time | DefaultsOption::All) {
                // 1. For each property name prop of << *"hour"*, *"minute"*, *"second"*
                // >>, do
                // 1. Set _formatOptions_.[[<<prop>>]] to *"numeric"*.
                // See
                // https://unicode.org/reports/tr35/tr35.html#UnicodeHourCycleIdentifier
                match hc {
                    HourCycle::H12 => {
                        skeleton.add_assign_2(c"hms".p());
                    }
                    HourCycle::H23 | HourCycle::Undefined => {
                        skeleton.add_assign_2(c"Hms".p());
                    }
                    HourCycle::H11 => {
                        skeleton.add_assign_2(c"Kms".p());
                    }
                    HourCycle::H24 => {
                        skeleton.add_assign_2(c"kms".p());
                    }
                }
            }
            // e. If dateTimeFormat.[[Hour]] is not undefined, then
            if has_hour_option {
                // v. Set dateTimeFormat.[[HourCycle]] to hc.
                date_time_format_hour_cycle = hc;
            } else {
                // f. Else,
                // Set dateTimeFormat.[[HourCycle]] to undefined.
                date_time_format_hour_cycle = HourCycle::Undefined;
            }
            rt::local!(skeleton_ustr, UnicodeString);
            construct_from_str_2(skeleton_ustr.raw(), skeleton.c_str().raw());
            let _skeleton_ustr = rt::guard(skeleton_ustr);
            icu_date_format.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(create_icu_date_format_from_cache(
                    icu_locale,
                    skeleton_ustr,
                    generator.get(),
                    date_time_format_hour_cycle,
                ))
                .0,
            ));
            if icu_date_format.get().is_null() {
                // Remove extensions and try again.
                {
                    rt::temp!(t, Locale);
                    construct_with_language(
                        t.p().raw(),
                        get_base_name(icu_locale.raw()),
                        ptr::null(),
                        ptr::null(),
                        ptr::null(),
                    );
                    assign_move(icu_locale.raw(), t.live().raw());
                }
                icu_date_format.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(create_icu_date_format_from_cache(
                        icu_locale,
                        skeleton_ustr,
                        generator.get(),
                        date_time_format_hour_cycle,
                    ))
                    .0,
                ));
                if icu_date_format.get().is_null() {
                    throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
                }
            }
        }
        // The creation of Calendar depends on timeZone so we have to put 13 after 17.
        // Also icu_date_format is not created until here.
        // 13. Set dateTimeFormat.[[Calendar]] to r.[[ca]].
        let object = icu_date_format.arrow();
        ((*object.cast::<Ptr<SimpleDateFormatVtable>>()).adopt_calendar)(object.raw(), calendar.release().raw());
        // 12.1.1 InitializeDateTimeFormat ( dateTimeFormat, locales, options )
        //
        // Steps 8-9 set opt.[[hc]] to value *other than undefined*
        // if "hour12" is set or "hourCycle" is set in the option.
        //
        // 9.2.6 resolve_locale (... )
        // Step 8.h / 8.i and 8.k
        //
        // An hour12 option always overrides an hourCycle option.
        // Additionally hour12 and hourCycle both clear out any existing Unicode
        // extension key in the input locale.
        //
        // See details in https://github.com/tc39/test262/pull/2035
        if maybe_get_hour12.from_just() || !matches!(maybe_hour_cycle.from_just(), HourCycle::Undefined) {
            let hc_extension_it = r.extensions.find_mut_less::<[i8; 3]>(Ptr::new(rt::literal(b"hc\0")));
            if ne(hc_extension_it, r.extensions.end_mut_2()) {
                if date_time_format_hour_cycle
                    != to_hour_cycle(Ptr::to(
                        &mut rt::scoped(string::with_value(hc_extension_it.second.c_str(), rt::zeroed!(allocator<i8>)))
                            .0,
                    ))
                {
                    // Remove -hc- if it does not agree with what we used.
                    status = U_ZERO_ERROR;
                    set_unicode_keyword_value(
                        resolved_locale.raw(),
                        rt::same_bytes::<StringPiece, rt::Words<u64, u64>>({
                            rt::local!(v, StringPiece);
                            construct_from_str(v.raw(), c"hc".as_ptr());
                            *v
                        }),
                        rt::same_bytes(StringPiece::from_ptrrtcvoid(Ptr::null())),
                        status.p().raw(),
                    );
                    rt::dcheck!(u_success(status) != 0);
                }
            }
        }
        rt::object!(Maybe<string>, maybe_locale_str = Intl::to_language_tag(resolved_locale));
        if maybe_locale_str.is_empty_2() {
            return MaybeDirectHandle::<Self>::new();
        }
        let locale_str: DirectHandle<String> = {
            rt::temp!(t, string);
            <DirectHandle<String>>::from_handle(
                isolate.factory().new_string_from_ascii_checked(
                    ({
                        maybe_locale_str.from_just_string_basic_string(t.p());
                        t.live()
                    })
                    .c_str(),
                    AllocationType::Young,
                ),
            )
        };
        let managed_locale = Managed::<Locale>::from(
            isolate,
            0,
            shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<Locale, Locale>>(Ptr::new(clone(
                icu_locale.raw(),
            ))),
            AllocationType::Young,
        );
        let managed_format = Managed::<SimpleDateFormat>::from(
            isolate,
            0,
            shared_ptr::from_unique_ptr(icu_date_format.p()),
            AllocationType::Young,
        );
        let managed_interval_format = Managed::<DateIntervalFormat>::from(
            isolate,
            0,
            shared_ptr::from_ptrrtcvoid(Ptr::null()),
            AllocationType::Young,
        );
        // Now all properties are ready, so we can allocate the result object.
        let date_time_format = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_fast_or_slow_js_object_from_map(map),
        ));
        date_time_format.set_flags(JSDateTimeFormatFlags::new(0));
        if !matches!(date_style, DateTimeStyle::Undefined) {
            date_time_format.set_date_style(date_style);
        }
        if !matches!(time_style, DateTimeStyle::Undefined) {
            date_time_format.set_time_style(time_style);
        }
        date_time_format.set_hour_cycle(date_time_format_hour_cycle);
        date_time_format.set_has_to_locale_string_time_zone(!to_locale_string_time_zone.is_empty());
        date_time_format.set_explicit_components_in_options(explicit_format_components);
        date_time_format.set_locale(locale_str.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        date_time_format.set_icu_locale(managed_locale.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        date_time_format.set_icu_simple_date_format(managed_format.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        date_time_format
            .set_icu_date_interval_format(managed_interval_format.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeDirectHandle::from_direct_handle(date_time_format)
    }
}

pub static GENERATOR_CACHE: rt::Global<
    LazyInstanceImpl<DateTimePatternGeneratorCache, DefaultConstructTrait<DateTimePatternGeneratorCache>>,
> = rt::Global::zeroed();

/// The list comes from third_party/icu/source/i18n/unicode/udat.h.
/// They're mapped to date_time_format components listed at
/// https://tc39.es/ecma402/#sec-datetimeformat-abstracts .
pub unsafe fn icu_date_field_id_to_date_type(field_id: i32, isolate: Ptr<Isolate>) -> DirectHandle<String> {
    match field_id as UDateFormatField {
        4294967295 => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().literal_string()),
        UDAT_YEAR_FIELD | UDAT_EXTENDED_YEAR_FIELD | UDAT_YEAR_WOY_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().year_string())
        }
        UDAT_YEAR_NAME_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().year_name_string())
        }
        UDAT_MONTH_FIELD | UDAT_STANDALONE_MONTH_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().month_string())
        }
        UDAT_DATE_FIELD => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().day_string()),
        UDAT_HOUR_OF_DAY1_FIELD | UDAT_HOUR_OF_DAY0_FIELD | UDAT_HOUR1_FIELD | UDAT_HOUR0_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().hour_string())
        }
        UDAT_MINUTE_FIELD => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().minute_string()),
        UDAT_SECOND_FIELD => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().second_string()),
        UDAT_DAY_OF_WEEK_FIELD | UDAT_DOW_LOCAL_FIELD | UDAT_STANDALONE_DAY_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().weekday_string())
        }
        UDAT_AM_PM_FIELD | UDAT_AM_PM_MIDNIGHT_NOON_FIELD | UDAT_FLEXIBLE_DAY_PERIOD_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().day_period_string())
        }
        UDAT_TIMEZONE_FIELD
        | UDAT_TIMEZONE_RFC_FIELD
        | UDAT_TIMEZONE_GENERIC_FIELD
        | UDAT_TIMEZONE_SPECIAL_FIELD
        | UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD
        | UDAT_TIMEZONE_ISO_FIELD
        | UDAT_TIMEZONE_ISO_LOCAL_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().time_zone_name_string())
        }
        UDAT_ERA_FIELD => <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().era_string()),
        UDAT_FRACTIONAL_SECOND_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().fractional_second_string())
        }
        UDAT_RELATED_YEAR_FIELD => {
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().related_year_string())
        }
        _ => {
            // Other UDAT_*_FIELD's cannot show up because there is no way to specify
            // them via options of Intl.date_time_format.
            unreachable!()
        }
    }
}

pub unsafe fn format_milliseconds_by_kind_to_array(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object, Handle<Object>>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::local!(fp_iter, FieldPositionIterator);
    construct_7(fp_iter.raw());
    let _fp_iter = rt::guard(fp_iter);
    let mut status = U_ZERO_ERROR;
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    rt::object!(
        OptionalUnicodeString,
        formatted = call_icu_format(
            icu_date_format.deref(),
            date_time_format.explicit_components_in_options(),
            kind,
            date_time_format.date_style(),
            date_time_format.time_style(),
            date_time_format.has_to_locale_string_time_zone(),
            is_plain,
            x,
            fp_iter,
            status.p()
        )
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    if !formatted.cast::<__optional_storage_base<UnicodeString, __optional_destruct_base<UnicodeString>>>().has_value()
    {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidArgumentForTemporal, value)
        );
    }
    rt::temp!(t, FieldPositionIterator);
    field_position_iterator_to_array(
        isolate,
        formatted.value_mut_2(),
        {
            construct_copy_field_position_iterator(t.p().raw(), fp_iter.raw());
            t.live()
        },
        output_source,
    )
}

pub unsafe fn format_milliseconds_by_kind_to_array_output_source(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    value: DirectHandle<Object, Handle<Object>>,
    kind: PatternKind,
    is_plain: bool,
    x: f64,
) -> MaybeDirectHandle<JSArray> {
    format_milliseconds_by_kind_to_array(isolate, date_time_format, value, kind, is_plain, x, true)
}

pub unsafe fn format_to_parts_with_temporal_support(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    x: DirectHandle<Object, Handle<Object>>,
    output_source: bool,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSArray> {
    // 1. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(x_record.p(), handle_date_time_value(isolate, date_time_format, x, method_name));
    format_milliseconds_by_kind_to_array(
        isolate,
        date_time_format,
        x,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
        output_source,
    )
}

pub unsafe fn format_milliseconds_to_array(
    isolate: Ptr<Isolate>,
    format: Ptr<SimpleDateFormat>,
    value: f64,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    rt::object!(formatted = UnicodeString::construct());
    rt::local!(fp_iter, FieldPositionIterator);
    construct_7(fp_iter.raw());
    let _fp_iter = rt::guard(fp_iter);
    let mut status = U_ZERO_ERROR;
    format_with_pos_iter(format.raw() as *const DateFormat, value, formatted.raw(), fp_iter.raw(), status.p().raw());
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::temp!(t, FieldPositionIterator);
    construct_copy_field_position_iterator(t.p().raw(), fp_iter.raw());
    field_position_iterator_to_array(isolate, formatted, t.live(), output_source)
}

pub unsafe fn format_milliseconds_to_array_output_source(
    isolate: Ptr<Isolate>,
    format: Ptr<SimpleDateFormat>,
    value: f64,
) -> MaybeDirectHandle<JSArray> {
    format_milliseconds_to_array(isolate, format, value, true)
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatToParts
    pub unsafe fn format_to_parts(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
        mut x: DirectHandle<Object, Handle<Object>>,
        output_source: bool,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSArray> {
        let factory = isolate.factory();
        if V8_FLAGS.harmony_temporal.to_value() {
            return format_to_parts_with_temporal_support(isolate, date_time_format, x, output_source, method_name);
        }
        if is_undefined_object(x.deref_object()) {
            x = DirectHandle::<Object, Handle<Object>>::from_direct_handle_number(
                factory.new_number_from_int64(JSDate::current_time_value(isolate)),
            );
        } else if !Object::to_number_object_direct_handle(isolate, x).to_number(x.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut date_value = Object::number_value_object(x.deref_object());
        if !DateCache::try_time_clip(date_value.p()) {
            throw_new_error!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
        }
        format_milliseconds_to_array(
            isolate,
            (*Ptr::to(&mut rt::scoped(date_time_format.icu_simple_date_format().ptr_simple_date_format()).0)).deref(),
            date_value,
            output_source,
        )
    }
}

pub unsafe fn field_position_iterator_to_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<UnicodeString>,
    fp_iter: Ptr<FieldPositionIterator>,
    output_source: bool,
) -> MaybeDirectHandle<JSArray> {
    let factory = isolate.factory();
    rt::scoped!(FieldPosition, fp = FieldPosition::new());
    let result = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    let length = formatted.length();
    if length == 0 {
        return MaybeDirectHandle::from_direct_handle(result);
    }
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    let mut substring = <DirectHandle<String>>::new();
    while next_with_fp(fp_iter.raw(), fp.p().raw()) != 0 {
        let begin_pos = fp.get_begin_index();
        let end_pos = fp.get_end_index();
        if previous_end_pos < begin_pos {
            assign_return_on_exception!(
                substring.p(),
                Intl::to_string_with_begin(isolate, formatted, previous_end_pos, begin_pos)
            );
            if output_source {
                Intl::add_element_with_additional_property_name(
                    isolate,
                    result,
                    index as u32,
                    icu_date_field_id_to_date_type(-1, isolate),
                    substring,
                    DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
                    DirectHandle::from_handle_internalized_string(isolate.factory().shared_string()),
                );
            } else {
                Intl::add_element(
                    isolate,
                    result,
                    index as u32,
                    icu_date_field_id_to_date_type(-1, isolate),
                    substring,
                );
            }
            index = index.wrapping_add(1);
        }
        assign_return_on_exception!(substring.p(), Intl::to_string_with_begin(isolate, formatted, begin_pos, end_pos));
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(fp.get_field(), isolate),
                substring,
                DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
                DirectHandle::from_handle_internalized_string(isolate.factory().shared_string()),
            );
        } else {
            Intl::add_element(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(fp.get_field(), isolate),
                substring,
            );
        }
        previous_end_pos = end_pos;
        index = index.wrapping_add(1);
    }
    if previous_end_pos < length {
        assign_return_on_exception!(
            substring.p(),
            Intl::to_string_with_begin(isolate, formatted, previous_end_pos, length)
        );
        if output_source {
            Intl::add_element_with_additional_property_name(
                isolate,
                result,
                index as u32,
                icu_date_field_id_to_date_type(-1, isolate),
                substring,
                DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
                DirectHandle::from_handle_internalized_string(isolate.factory().shared_string()),
            );
        } else {
            Intl::add_element(isolate, result, index as u32, icu_date_field_id_to_date_type(-1, isolate), substring);
        }
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(result.deref()));
    MaybeDirectHandle::from_direct_handle(result)
}

impl JSDateTimeFormat {
    pub unsafe fn get_available_locales() -> Ptr<SetStringString> { Intl::get_available_locales_for_date_format() }

    pub unsafe fn hour_cycle_as_string(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        match self.hour_cycle() {
            HourCycle::Undefined => Handle_2::<String>::from_handle(isolate.factory().undefined_string()),
            HourCycle::H11 => Handle_2::<String>::from_handle(isolate.factory().h11_string()),
            HourCycle::H12 => Handle_2::<String>::from_handle(isolate.factory().h12_string()),
            HourCycle::H23 => Handle_2::<String>::from_handle(isolate.factory().h23_string()),
            HourCycle::H24 => Handle_2::<String>::from_handle(isolate.factory().h24_string()),
        }
    }
}

pub unsafe fn add_part_for_format_range(
    isolate: Ptr<Isolate>,
    array: DirectHandle<JSArray>,
    string: Ptr<UnicodeString>,
    index: i32,
    field: i32,
    start: i32,
    end: i32,
    tracker: Ptr<FormatRangeSourceTracker>,
) -> Maybe<bool> {
    let mut substring = <DirectHandle<String>>::new();
    if !Intl::to_string_with_begin(isolate, string, start, end).to(substring.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    Intl::add_element_with_additional_property_name(
        isolate,
        array,
        index as u32,
        icu_date_field_id_to_date_type(field, isolate),
        substring,
        DirectHandle::from_handle_internalized_string(isolate.factory().source_string()),
        Intl::source_string(isolate, tracker.get_source(start, end)),
    );
    just(true)
}

/// If this function return a value, it could be a throw of type_error, or normal
/// formatted string. If it return a nullopt the caller should call the fallback
/// function.
pub unsafe fn formatted_to_string(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
) -> optional_3<MaybeDirectHandle<String>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(result.raw(), formatted.raw(), status.p().raw());
    let _result = rt::guard(result);
    if u_failure(status) != 0 {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::local!(cfpos, ConstrainedFieldPosition);
    construct_6(cfpos.raw());
    let _cfpos = rt::guard(cfpos);
    while ((*formatted.cast::<Ptr<FormattedValueVtable>>()).next_position)(
        formatted.raw(),
        cfpos.raw(),
        status.p().raw(),
    ) != 0
    {
        if cfpos.get_category() == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            rt::object!(UnicodeString, t = replace_unicode_spaces(result));
            return optional_3::from_value_3::<_, String>(Intl::to_string(isolate, t));
        }
    }
    optional_3::from_nullopt_t(NULLOPT)
}

/// A helper function to convert the FormattedDateInterval to a
/// MaybeHandle<JSArray> for the implementation of formatRangeToParts.
/// If this function return a value, it could be a throw of type_error, or normal
/// formatted parts in JSArray. If it return a nullopt the caller should call
/// the fallback function.
pub unsafe fn formatted_date_interval_to_js_array(
    isolate: Ptr<Isolate>,
    formatted: Ptr<FormattedValue>,
) -> optional_3<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    rt::local!(result, UnicodeString);
    ((*formatted.cast::<Ptr<FormattedValueVtable>>()).to_string)(result.raw(), formatted.raw(), status.p().raw());
    let _result = rt::guard(result);
    {
        rt::object!(UnicodeString, t = replace_unicode_spaces(result));
        assign_move_unicode_string(result.raw(), t.raw());
    }
    let factory = isolate.factory();
    let array = <DirectHandle<JSArray>>::from_handle(factory.new_js_array(
        0,
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ));
    rt::local!(cfpos, ConstrainedFieldPosition);
    construct_6(cfpos.raw());
    let _cfpos = rt::guard(cfpos);
    let mut index: i32 = 0;
    let mut previous_end_pos: i32 = 0;
    rt::local!(tracker = FormatRangeSourceTracker::construct());
    let mut output_range = false;
    while ((*formatted.cast::<Ptr<FormattedValueVtable>>()).next_position)(
        formatted.raw(),
        cfpos.raw(),
        status.p().raw(),
    ) != 0
    {
        let category = cfpos.get_category();
        let field = cfpos.get_field();
        let start = cfpos.get_start();
        let limit = cfpos.get_limit();
        if category == UFIELD_CATEGORY_DATE_INTERVAL_SPAN as i32 {
            rt::dcheck!(field <= 2);
            output_range = true;
            (*tracker).add(field, start, limit);
        } else {
            rt::dcheck!(category == UFIELD_CATEGORY_DATE as i32);
            if start > previous_end_pos {
                // Add "literal" from the previous end position to the start if
                // necessary.
                let maybe_added =
                    add_part_for_format_range(isolate, array, result, index, -1, previous_end_pos, start, tracker);
                maybe_return!(
                    maybe_added,
                    optional_3::<MaybeDirectHandle<JSArray>>::from_value_handle(Handle_2::<JSArray>::new())
                );
                previous_end_pos = start;
                index = index.wrapping_add(1);
            }
            let maybe_added = add_part_for_format_range(isolate, array, result, index, field, start, limit, tracker);
            maybe_return!(
                maybe_added,
                optional_3::<MaybeDirectHandle<JSArray>>::from_value_handle(Handle_2::<JSArray>::new())
            );
            previous_end_pos = limit;
            index = index.wrapping_add(1);
        }
    }
    let end = result.length();
    // Add "literal" in the end if necessary.
    if end > previous_end_pos {
        let maybe_added = add_part_for_format_range(isolate, array, result, index, -1, previous_end_pos, end, tracker);
        maybe_return!(
            maybe_added,
            optional_3::<MaybeDirectHandle<JSArray>>::from_value_handle(Handle_2::<JSArray>::new())
        );
    }
    if u_failure(status) != 0 {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    JSObject::validate_elements(isolate, Tagged::from_tagged(array.deref()));
    if output_range {
        return optional_3::from_value_3::<_, JSArray>(array);
    }
    optional_3::from_nullopt_t(NULLOPT)
}

/// https://tc39.es/ecma262/#sec-partitiondatetimerangepattern
pub unsafe fn partition_date_time_range_pattern_js_array(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: Ptr<i8>,
) -> optional_3<MaybeDirectHandle<JSArray>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(x.p()) {
        throw_new_error_3!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(y.p()) {
        throw_new_error_3!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    rt::scoped!(unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>, format = lazy_create_date_interval_format(isolate, date_time_format, PatternKind::Date, date_time_format.date_style(), date_time_format.time_style(), date_time_format.has_to_locale_string_time_zone()));
    if format.get().is_null() {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    let object = date_format.arrow().cast::<DateFormat>();
    let calendar = Ptr::new(((*object.cast::<Ptr<DateFormatVtable>>()).get_calendar)(object.raw()));
    // is_plain is false since this is a non-Temporal codepath
    call_icu_format_range_js_array(isolate, date_time_format, format.get(), calendar, /* is_plain */ false, x, y)
}

pub unsafe fn partition_date_time_range_pattern_string(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x: f64,
    mut y: f64,
    method_name: Ptr<i8>,
) -> optional_3<MaybeDirectHandle<String>> {
    // 1. Let x be TimeClip(x).
    // 2. If x is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(x.p()) {
        throw_new_error_3!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    // 3. Let y be TimeClip(y).
    // 4. If y is NaN, throw a RangeError exception.
    if !DateCache::try_time_clip(y.p()) {
        throw_new_error_3!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    rt::scoped!(unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>, format = lazy_create_date_interval_format(isolate, date_time_format, PatternKind::Date, date_time_format.date_style(), date_time_format.time_style(), date_time_format.has_to_locale_string_time_zone()));
    if format.get().is_null() {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    let object = date_format.arrow().cast::<DateFormat>();
    let calendar = Ptr::new(((*object.cast::<Ptr<DateFormatVtable>>()).get_calendar)(object.raw()));
    // is_plain is false since this is a non-Temporal codepath
    call_icu_format_range_string(isolate, date_time_format, format.get(), calendar, /* is_plain */ false, x, y)
}

/// The shared code between formatRange and formatRangeToParts
pub unsafe fn call_icu_format_range_js_array(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    format: Ptr<DateIntervalFormat>,
    calendar: Ptr<Calendar>,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional_3<MaybeDirectHandle<JSArray>> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, c1 = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(((*calendar.cast::<Ptr<CalendarVtable>>()).clone)(calendar.raw()))));
    rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, c2 = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(((*calendar.cast::<Ptr<CalendarVtable>>()).clone)(calendar.raw()))));
    c1.set_time(x, status.p());
    c2.set_time(y, status.p());
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(c1.arrow().raw(), get_gmt());
        set_time_zone(c2.arrow().raw(), get_gmt());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::local!(formatted, FormattedDateInterval);
    format_to_value(formatted.raw(), format.raw(), c1.deref().raw(), c2.deref().raw(), status.p().raw());
    let _formatted = rt::guard(formatted);
    if u_failure(status) != 0 {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    formatted_date_interval_to_js_array(isolate, formatted.cast())
}

pub unsafe fn call_icu_format_range_string(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    format: Ptr<DateIntervalFormat>,
    calendar: Ptr<Calendar>,
    is_plain: bool,
    x: f64,
    y: f64,
) -> optional_3<MaybeDirectHandle<String>> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, c1 = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(((*calendar.cast::<Ptr<CalendarVtable>>()).clone)(calendar.raw()))));
    rt::scoped!(unique_ptr<Calendar, default_delete<Calendar>>, c2 = unique_ptr::<Calendar, default_delete<Calendar>>::with_ptr(Ptr::new(((*calendar.cast::<Ptr<CalendarVtable>>()).clone)(calendar.raw()))));
    c1.set_time(x, status.p());
    c2.set_time(y, status.p());
    if is_plain {
        // 12. If isPlain is true, let timeZone be "+00:00"; else let timeZone be
        // dateTimeFormat.[[TimeZone]].

        set_time_zone(c1.arrow().raw(), get_gmt());
        set_time_zone(c2.arrow().raw(), get_gmt());
    }
    // We need to format by Calendar because we need the Gregorian change
    // adjustment already in the SimpleDateFormat to set the correct value of date
    // older than Oct 15, 1582.
    rt::local!(formatted, FormattedDateInterval);
    format_to_value(formatted.raw(), format.raw(), c1.deref().raw(), c2.deref().raw(), status.p().raw());
    let _formatted = rt::guard(formatted);
    if u_failure(status) != 0 {
        throw_new_error_3!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    formatted_to_string(isolate, formatted.cast())
}

pub unsafe fn format_range_common_with_temporal_support_js_array(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object, Handle<Object>>,
    mut y_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSArray> {
    let x_is_temporal = is_temporal_object(x_obj);
    let y_is_temporal = is_temporal_object(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_number(x_obj.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, y_obj).to_number(y_obj.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !same_temporal_type(x_obj, y_obj) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidArgumentForTemporal, y_obj)
            );
        }
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(x_record.p(), handle_date_time_value(isolate, date_time_format, x_obj, method_name));
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(y_record.p(), handle_date_time_value(isolate, date_time_format, y_obj, method_name));
    rt::scoped!(unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>, format = lazy_create_date_interval_format(isolate, date_time_format, x_record.kind, date_time_format.date_style(), date_time_format.time_style(), date_time_format.has_to_locale_string_time_zone()));
    if format.get().is_null() {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    // DCHECK(x_record.is_plain == y_record.is_plain);
    let result = call_icu_format_range_js_array(
        isolate,
        date_time_format,
        format.get(),
        {
            let object = icu_date_format.arrow().cast::<DateFormat>();
            Ptr::new(((*object.cast::<Ptr<DateFormatVtable>>()).get_calendar)(object.raw()))
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *result.deref_mut_2();
    }
    format_milliseconds_by_kind_to_array_output_source(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn format_range_common_with_temporal_support_string(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object, Handle<Object>>,
    mut y_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<String> {
    let x_is_temporal = is_temporal_object(x_obj);
    let y_is_temporal = is_temporal_object(y_obj);
    // These steps come from formatRange/formatRangeToParts

    // 4. Let x be ?ToDateTimeFormattable(startDate).
    if !x_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, x_obj).to_number(x_obj.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 4. Let y be ?ToDateTimeFormattable(startDate).
    if !y_is_temporal {
        if !Object::to_number_object_direct_handle(isolate, y_obj).to_number(y_obj.p()) {
            // DCHECK((isolate)->has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    }
    // 5. If either of ! IsTemporalObject(x) or ! IsTemporalObject(y) is true,
    // then
    if x_is_temporal || y_is_temporal {
        // a. If ! SameTemporalType(x, y) is false, throw a TypeError exception.
        if !same_temporal_type(x_obj, y_obj) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_object_direct_handle(MessageTemplate::InvalidArgumentForTemporal, y_obj)
            );
        }
    }
    // 6. Let x be ? HandleDateTimeValue(dateTimeFormat, x).
    let mut x_record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(x_record.p(), handle_date_time_value(isolate, date_time_format, x_obj, method_name));
    // 7. Let y be ? HandleDateTimeValue(dateTimeFormat, y).
    let mut y_record = rt::room!(DateTimeValueRecord);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(y_record.p(), handle_date_time_value(isolate, date_time_format, y_obj, method_name));
    rt::scoped!(unique_ptr<DateIntervalFormat, default_delete<DateIntervalFormat>>, format = lazy_create_date_interval_format(isolate, date_time_format, x_record.kind, date_time_format.date_style(), date_time_format.time_style(), date_time_format.has_to_locale_string_time_zone()));
    if format.get().is_null() {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    rt::scoped!(
        ManagedPtr<SimpleDateFormat>,
        icu_date_format = date_time_format.icu_simple_date_format().ptr_simple_date_format()
    );
    // 17. Assert: xFormatRecord.[[IsPlain]] = yFormatRecord.[[IsPlain]].
    // DCHECK(x_record.is_plain == y_record.is_plain);
    let result = call_icu_format_range_string(
        isolate,
        date_time_format,
        format.get(),
        {
            let object = icu_date_format.arrow().cast::<DateFormat>();
            Ptr::new(((*object.cast::<Ptr<DateFormatVtable>>()).get_calendar)(object.raw()))
        },
        x_record.is_plain,
        x_record.epoch_milliseconds,
        y_record.epoch_milliseconds,
    );
    if result.base.base.base.base.base.has_value() {
        return *result.deref_mut_2();
    }
    format_milliseconds_by_kind_to_string(
        isolate,
        date_time_format,
        x_obj,
        x_record.kind,
        x_record.is_plain,
        x_record.epoch_milliseconds,
    )
}

pub unsafe fn format_range_common_js_array(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object, Handle<Object>>,
    mut y_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSArray> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::to_number_object_direct_handle(isolate, x_obj).to_number(x_obj.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let x = Object::number_value_object(x_obj.deref_object());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::to_number_object_direct_handle(isolate, y_obj).to_number(y_obj.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let y = Object::number_value_object(y_obj.deref_object());
    let result = partition_date_time_range_pattern_js_array(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *result.deref_mut_2();
    }
    format_milliseconds_to_array_output_source(
        isolate,
        (*Ptr::to(&mut rt::scoped(date_time_format.icu_simple_date_format().ptr_simple_date_format()).0)).deref(),
        x,
    )
}

pub unsafe fn format_range_common_string(
    isolate: Ptr<Isolate>,
    date_time_format: DirectHandle<JSDateTimeFormat>,
    mut x_obj: DirectHandle<Object, Handle<Object>>,
    mut y_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<String> {
    // 4. Let x be ? ToNumber(startDate).
    if !Object::to_number_object_direct_handle(isolate, x_obj).to_number(x_obj.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let x = Object::number_value_object(x_obj.deref_object());
    // 5. Let y be ? ToNumber(endDate).
    if !Object::to_number_object_direct_handle(isolate, y_obj).to_number(y_obj.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let y = Object::number_value_object(y_obj.deref_object());
    let result = partition_date_time_range_pattern_string(isolate, date_time_format, x, y, method_name);
    if result.base.base.base.base.base.has_value() {
        return *result.deref_mut_2();
    }
    format_date_time(
        isolate,
        (*Ptr::to(&mut rt::scoped(date_time_format.icu_simple_date_format().ptr_simple_date_format()).0)).deref(),
        x,
    )
}

impl JSDateTimeFormat {
    /// https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatRange
    pub unsafe fn format_range(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object, Handle<Object>>,
        y: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<String> {
        // Track newer feature formatRange and formatRangeToParts.
        isolate.count_usage(UseCounterFeature::DateTimeFormatRange);
        if V8_FLAGS.harmony_temporal.to_value() {
            // For Temporal enable support.
            return format_range_common_with_temporal_support_string(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        format_range_common_string(isolate, date_time_format, x, y, method_name)
    }

    /// https://tc39.es/ecma402/sec-Intl.DateTimeFormat.prototype.formatRangeToParts
    pub unsafe fn format_range_to_parts(
        isolate: Ptr<Isolate>,
        date_time_format: DirectHandle<Self>,
        x: DirectHandle<Object, Handle<Object>>,
        y: DirectHandle<Object, Handle<Object>>,
        method_name: Ptr<i8>,
    ) -> MaybeDirectHandle<JSArray> {
        // Track newer feature formatRange and formatRangeToParts.
        isolate.count_usage(UseCounterFeature::DateTimeFormatRange);
        if V8_FLAGS.harmony_temporal.to_value() {
            // For Temporal enable support.
            return format_range_common_with_temporal_support_js_array(isolate, date_time_format, x, y, method_name);
        }
        // Pre Temporal implementation.
        format_range_common_js_array(isolate, date_time_format, x, y, method_name)
    }
}

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::comp::__Cr___less_a4035;
use crate::lib::__atomic::atomic::atomic_u32;
use crate::lib::__charconv::to_chars_result::to_chars_result;
use crate::lib::__exception::exception::exception;
use crate::lib::__functional::function::bad_function_call;
use crate::lib::__locale_dir::locale::{locale, locale_facet, locale_id};
use crate::lib::__memory::shared_count::{__shared_count, __shared_weak_count};
use crate::lib::__memory::shared_ptr::__sp_mut;
use crate::lib::__new::exceptions::bad_array_new_length;
use crate::lib::__optional::common::bad_optional_access;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__utility::pair::pair_string_view_string_view;
use crate::lib::__vector::vector::{vector_f64, vector_i8_ptr, vector_pair_f64_usize};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::ios::{ios_base, ios_base_Init, ios_base_event};
use crate::lib::istream::istream;
use crate::lib::stdexcept::{invalid_argument, length_error, logic_error, out_of_range};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::internal::atomic_hook::base_internal_AtomicHook_fn_ec1d5;
use crate::lib::third_party::abseil_cpp::absl::base::internal::scheduling_mode::SchedulingMode;
use crate::lib::third_party::abseil_cpp::absl::base::internal::spinlock_wait::SpinLockWaitTransition;
use crate::lib::third_party::abseil_cpp::absl::base::internal::thread_identity::ThreadIdentity;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::int128;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::{Cord, Cord_InlineRep};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cord_internal::InlineData;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::cordz_update_tracker::CordzUpdateTracker_MethodIdentifier;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::ostringstream::OStringStream;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::lib::third_party::abseil_cpp::absl::synchronization::internal::kernel_timeout::KernelTimeout;
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::{CondVar, Mutex, OnDeadlockCycle};
use crate::lib::third_party::abseil_cpp::absl::time::time::Time;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, Locale_Iterator_};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::{UnicodeString, UnicodeString_EInvariant};
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::simdutf::simdutf::{base64_options, last_chunk_handling_options, result};
use crate::lib::typeinfo::type_info;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::{pthread_attr_t, pthread_mutexattr_t};
use crate::lib::x86_64_linux_gnu::bits::resource::{__rlimit_resource, rlimit};
use crate::lib::x86_64_linux_gnu::bits::semaphore::sem_t;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::__sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::opaque::{
    Duration, Instant, LogMessage_LogMessageData, ParsedDate, ParsedDateTime, ParsedZonedDateTime, PlainDate,
    PlainDateTime, PlainMonthDay, PlainTime, PlainYearMonth, Provider, UEnumeration, UResourceBundle, ZonedDateTime,
    __dirstream,
};
#[cfg(feature = "benchmarks")]
use crate::lib::__random::random_device::random_device;
#[cfg(feature = "benchmarks")]
use crate::lib::linux::perf_event::perf_event_attr;
#[cfg(feature = "benchmarks")]
use crate::third_party::libpfm4::src::include::perfmon::pfmlib::pfm_os_t;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc::PartitionAllocator;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::{PartitionOptions, PartitionRoot};
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::SchedulerLoopQuarantineConfig;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::shim::allocator_shim::BucketDistribution;
#[cfg(feature = "shell")]
use crate::lib::third_party::partition_alloc::src::partition_alloc::tagging::TagViolationReportingMode;
#[cfg(feature = "shell")]
use crate::lib::x86_64_linux_gnu::bits::waitflags::idtype_t;
#[cfg(feature = "shell")]
use crate::lib::x86_64_linux_gnu::sys::select::fd_set;
#[cfg(feature = "testing")]
use crate::lib::__chrono::system_clock::system_clock;
#[cfg(feature = "testing")]
use crate::lib::__chrono::time_point::time_point;
#[cfg(feature = "testing")]
use crate::lib::__condition_variable::condition_variable::condition_variable;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::directory_entry::directory_entry;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::directory_iterator::directory_iterator;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::directory_options::directory_options;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::file_status::file_status;
#[cfg(feature = "testing")]
use crate::lib::__filesystem::path::path;
#[cfg(feature = "testing")]
use crate::lib::__mutex::unique_lock::unique_lock_mutex;
#[cfg(feature = "testing")]
use crate::lib::__system_error::error_category::error_category;
#[cfg(feature = "testing")]
use crate::lib::__system_error::error_code::error_code;
#[cfg(feature = "testing")]
use crate::lib::netdb::addrinfo;
#[cfg(feature = "tests")]
use crate::lib::__charconv::chars_format::chars_format;
#[cfg(feature = "unittests")]
use crate::lib::__exception::exception_ptr::exception_ptr;
#[cfg(feature = "unittests")]
use crate::lib::__filesystem::copy_options::copy_options;
#[cfg(feature = "unittests")]
use crate::lib::__filesystem::recursive_directory_iterator::recursive_directory_iterator;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_UnrecognizedFlag;
#[cfg(feature = "unittests")]
use crate::lib::future::__assoc_sub_state;
#[cfg(feature = "unittests")]
use crate::lib::glob::glob_t;
#[cfg(feature = "unittests")]
use crate::lib::json::reader::{CharReader, CharReaderBuilder};
#[cfg(feature = "unittests")]
use crate::lib::json::value::{Value, ValueType};
#[cfg(feature = "unittests")]
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriter_Factory};
#[cfg(feature = "unittests")]
use crate::lib::setjmp::__jmp_buf_tag;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::commandlineflag::CommandLineFlag;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::FlagImpl;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::CheckOpMessageBuilder;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{
    LogMessage, LogMessageFatal, LogMessage_OstreamView,
};
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::gaussian_distribution::gaussian_distribution_base_Tables;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::random::internal::randen::Randen;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::stringify_sink::StringifySink;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::strings::str_split::ByChar;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::platform::platform_unittest::SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_TestData;
#[cfg(feature = "v8")]
use crate::lib::__chrono::duration::{microseconds, nanoseconds};
#[cfg(feature = "v8")]
use crate::lib::__mutex::mutex::mutex;
#[cfg(feature = "v8")]
use crate::lib::__thread::thread::{__thread_specific_ptr___thread_struct, __thread_struct, thread};
#[cfg(feature = "v8")]
use crate::lib::openssl::sha2::sha256_state_st;
#[cfg(feature = "v8")]
use crate::lib::regex::{__match_any_but_newline_i8, __state_i8};
#[cfg(feature = "v8")]
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{Streamable, UntypedFormatSpecImpl};
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    FormatConversionSpecImpl, FormatRawSinkImpl, FormatSinkImpl,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::udatamem::UDataMemory;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::bytestream::ByteSink;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::char16ptr::ConstChar16Ptr;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::localebuilder::LocaleBuilder;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::localematcher::{
    LocaleMatcher, LocaleMatcher_Builder, LocaleMatcher_Result_,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::locdspnm::LocaleDisplayNames;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::normalizer2::Normalizer2;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::parseerr::UParseError;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::uchar::{UProperty, UPropertyNameChoice};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::ucurr::UCurrNameStyle;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::udata::UDataFileAccess;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::uloc::ULocAvailableType;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::unorm2::UNormalization2Mode;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::common::unicode::usetiter::UnicodeSetIterator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, Calendar_EDaysOfWeek};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::currunit::CurrencyUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::{DateFormat, DateFormat_EStyle};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::decimfmt::DecimalFormat;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtfmtsym::DateFormatSymbols;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{DateIntervalFormat, FormattedDateInterval};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::DateTimePatternGenerator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::ConstrainedFieldPosition;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::gregocal::GregorianCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::{FormattedList, ListFormatter};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    FractionPrecision, IncrementPrecision, IntegerWidth, LocalizedNumberFormatter, Notation, NumberFormatterSettings,
    Precision, Scale, ScientificNotation, StringProp, SymbolsWrapper, UnlocalizedNumberFormatter,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numberrangeformatter::{
    FormattedNumberRange, LocalizedNumberRangeFormatter, NumberRangeFormatterSettings, UnlocalizedNumberRangeFormatter,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::numsys::NumberingSystem;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::PluralRules;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    FormattedRelativeDateTime, RelativeDateTimeFormatter,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZone_EDisplayType};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::tztrans::TimeZoneTransition;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::ucal::USystemTimeZoneType;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::udat::UDateFormatHourCycle;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::udatpg::{
    UDateTimePGDisplayWidth, UDateTimePatternField, UDateTimePatternMatchOptions,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::ulistformatter::{UListFormatterType, UListFormatterWidth};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::unum::UNumberFormatStyle;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::unumberformatter::{
    UNumberRoundingPriority, UNumberSignDisplay, UNumberTrailingZeroDisplay, UNumberUnitWidth,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::unumberoptions::{
    UNumberFormatRoundingMode, UNumberGroupingStrategy,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::upluralrules::UPluralType;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::{
    UDateRelativeDateTimeFormatterStyle, URelativeDateTimeUnit,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::capi_AnyCalendarKind;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::capi_ArithmeticOverflow;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::capi_DifferenceSettings;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::capi_Disambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::capi_DisplayCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::capi_DisplayOffset;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::capi_DisplayTimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::{
    temporal_rs_Duration_add_result, temporal_rs_Duration_compare_with_provider_result,
    temporal_rs_Duration_create_result, temporal_rs_Duration_from_partial_duration_result,
    temporal_rs_Duration_from_utf16_result, temporal_rs_Duration_from_utf8_result,
    temporal_rs_Duration_round_with_provider_result, temporal_rs_Duration_subtract_result,
    temporal_rs_Duration_to_string_result, temporal_rs_Duration_total_with_provider_result,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::capi_I128Nanoseconds;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::{
    temporal_rs_Instant_add_result, temporal_rs_Instant_from_epoch_milliseconds_result,
    temporal_rs_Instant_from_utf16_result, temporal_rs_Instant_from_utf8_result, temporal_rs_Instant_round_result,
    temporal_rs_Instant_since_result, temporal_rs_Instant_subtract_result,
    temporal_rs_Instant_to_ixdtf_string_with_provider_result,
    temporal_rs_Instant_to_zoned_date_time_iso_with_provider_result, temporal_rs_Instant_try_new_result,
    temporal_rs_Instant_until_result,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::capi_OffsetDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::{temporal_rs_OwnedRelativeTo_from_utf16_with_provider_result,
temporal_rs_OwnedRelativeTo_from_utf8_with_provider_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::{temporal_rs_ParsedDate_from_utf16_result,
    temporal_rs_ParsedDate_from_utf8_result, temporal_rs_ParsedDate_month_day_from_utf16_result, temporal_rs_ParsedDate_month_day_from_utf8_result,
temporal_rs_ParsedDate_year_month_from_utf16_result, temporal_rs_ParsedDate_year_month_from_utf8_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::{temporal_rs_ParsedDateTime_from_utf16_result,
temporal_rs_ParsedDateTime_from_utf8_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::{temporal_rs_ParsedZonedDateTime_from_utf16_with_provider_result,
temporal_rs_ParsedZonedDateTime_from_utf8_with_provider_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{PartialDate_option,
capi_PartialDate};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::capi_PartialDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::capi_PartialDuration;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::capi_PartialTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::capi_PartialZonedDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::{
    temporal_rs_PlainDate_add_result, temporal_rs_PlainDate_epoch_ms_for_utc_result,
    temporal_rs_PlainDate_from_parsed_result, temporal_rs_PlainDate_from_partial_result,
    temporal_rs_PlainDate_since_result, temporal_rs_PlainDate_subtract_result,
    temporal_rs_PlainDate_to_plain_date_time_result, temporal_rs_PlainDate_to_plain_month_day_result,
    temporal_rs_PlainDate_to_plain_year_month_result, temporal_rs_PlainDate_to_zoned_date_time_with_provider_result,
    temporal_rs_PlainDate_try_new_result, temporal_rs_PlainDate_until_result, temporal_rs_PlainDate_with_result,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::{temporal_rs_PlainDateTime_add_result,
    temporal_rs_PlainDateTime_epoch_ms_for_utc_result, temporal_rs_PlainDateTime_from_parsed_result, temporal_rs_PlainDateTime_from_partial_result,
    temporal_rs_PlainDateTime_round_result, temporal_rs_PlainDateTime_since_result, temporal_rs_PlainDateTime_subtract_result,
    temporal_rs_PlainDateTime_to_ixdtf_string_result, temporal_rs_PlainDateTime_to_zoned_date_time_with_provider_result, temporal_rs_PlainDateTime_try_new_result,
temporal_rs_PlainDateTime_until_result, temporal_rs_PlainDateTime_with_result, temporal_rs_PlainDateTime_with_time_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::{temporal_rs_PlainMonthDay_epoch_ms_for_utc_result,
    temporal_rs_PlainMonthDay_from_parsed_result, temporal_rs_PlainMonthDay_from_partial_result, temporal_rs_PlainMonthDay_to_plain_date_result,
temporal_rs_PlainMonthDay_try_new_with_overflow_result, temporal_rs_PlainMonthDay_with_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::{
    temporal_rs_PlainTime_add_result, temporal_rs_PlainTime_epoch_ms_for_utc_result,
    temporal_rs_PlainTime_from_partial_result, temporal_rs_PlainTime_from_utf16_result,
    temporal_rs_PlainTime_from_utf8_result, temporal_rs_PlainTime_round_result, temporal_rs_PlainTime_since_result,
    temporal_rs_PlainTime_subtract_result, temporal_rs_PlainTime_to_ixdtf_string_result,
    temporal_rs_PlainTime_try_new_result, temporal_rs_PlainTime_until_result, temporal_rs_PlainTime_with_result,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::{temporal_rs_PlainYearMonth_add_result,
    temporal_rs_PlainYearMonth_epoch_ms_for_utc_result, temporal_rs_PlainYearMonth_from_parsed_result, temporal_rs_PlainYearMonth_from_partial_result,
    temporal_rs_PlainYearMonth_since_result, temporal_rs_PlainYearMonth_subtract_result, temporal_rs_PlainYearMonth_to_plain_date_result,
temporal_rs_PlainYearMonth_try_new_with_overflow_result, temporal_rs_PlainYearMonth_until_result, temporal_rs_PlainYearMonth_with_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::temporal_rs_Provider_new_zoneinfo64_result;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::capi_RelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::capi_RoundingOptions;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::capi_Sign;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    TimeZone_option, capi_TimeZone, temporal_rs_TimeZone_identifier_with_provider_result,
    temporal_rs_TimeZone_try_from_identifier_str_with_provider_result, temporal_rs_TimeZone_try_from_offset_str_result,
    temporal_rs_TimeZone_try_from_str_with_provider_result, temporal_rs_TimeZone_utc_with_provider_result,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::capi_ToStringRoundingOptions;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::capi_TransitionDirection;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::capi_Unit;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::{temporal_rs_ZonedDateTime_add_with_provider_result,
    temporal_rs_ZonedDateTime_equals_with_provider_result, temporal_rs_ZonedDateTime_from_parsed_with_provider_result, temporal_rs_ZonedDateTime_from_partial_with_provider_result,
    temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider_result, temporal_rs_ZonedDateTime_hours_in_day_with_provider_result,
    temporal_rs_ZonedDateTime_offset_result, temporal_rs_ZonedDateTime_round_with_provider_result, temporal_rs_ZonedDateTime_since_with_provider_result,
    temporal_rs_ZonedDateTime_start_of_day_with_provider_result, temporal_rs_ZonedDateTime_subtract_with_provider_result, temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider_result,
    temporal_rs_ZonedDateTime_try_new_with_provider_result, temporal_rs_ZonedDateTime_until_with_provider_result, temporal_rs_ZonedDateTime_with_plain_time_and_provider_result,
temporal_rs_ZonedDateTime_with_timezone_with_provider_result, temporal_rs_ZonedDateTime_with_with_provider_result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, DiplomatU32View, DiplomatWrite};
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::dirent::dirent;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_mutex_t;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::socket::sockaddr;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::sys::poll::pollfd;

#[cfg(feature = "v8")]
unsafe extern "C" {
    pub fn opendir(p0: *const i8) -> *mut __dirstream;
    pub fn closedir(p0: *mut __dirstream) -> i32;
    #[link_name = "readdir64"]
    pub fn readdir(p0: *mut __dirstream) -> *mut dirent;
    #[link_name = "fcntl"]
    pub fn fcntl_c695b(p0: i32, p1: i32, p2: i32) -> i32;
    #[link_name = "open64"]
    pub fn open64_2f2ec(p0: *const i8, p1: i32, p2: i32) -> i32;
    pub fn malloc_usable_size(p0: *mut rt::c_void) -> usize;
    pub fn kill(p0: i32, p1: i32) -> i32;
    pub fn raise(p0: i32) -> i32;
    pub fn sigaddset(p0: *mut __sigset_t, p1: i32) -> i32;
    pub fn posix_spawn_file_actions_init(p0: *mut posix_spawn_file_actions_t) -> i32;
    pub fn posix_spawn_file_actions_destroy(p0: *mut posix_spawn_file_actions_t) -> i32;
    pub fn posix_spawn_file_actions_adddup2(p0: *mut posix_spawn_file_actions_t, p1: i32, p2: i32) -> i32;
    pub fn fdopen(p0: i32, p1: *const i8) -> *mut _IO_FILE;
    pub fn setvbuf(p0: *mut _IO_FILE, p1: *mut i8, p2: i32, p3: usize) -> i32;
    pub fn fputc(p0: i32, p1: *mut _IO_FILE) -> i32;
    pub fn fputs(p0: *const i8, p1: *mut _IO_FILE) -> i32;
    pub fn rewind(p0: *mut _IO_FILE);
    pub fn feof(p0: *mut _IO_FILE) -> i32;
    pub fn posix_memalign(p0: *mut *mut rt::c_void, p1: usize, p2: usize) -> i32;
    pub fn atexit(p0: Option<unsafe extern "C" fn()>) -> i32;
    pub fn getenv(p0: *const i8) -> *mut i8;
    pub fn setenv(p0: *const i8, p1: *const i8, p2: i32) -> i32;
    pub fn mkdtemp(p0: *mut i8) -> *mut i8;
    pub fn strncmp(p0: *const i8, p1: *const i8, p2: usize) -> i32;
    pub fn strdup(p0: *const i8) -> *mut i8;
    pub fn strchr(p0: *const i8, p1: i32) -> *mut i8;
    pub fn strrchr(p0: *const i8, p1: i32) -> *mut i8;
    pub fn strftime(p0: *mut i8, p1: usize, p2: *const i8, p3: *const tm) -> usize;
    pub fn pipe(p0: *mut i32) -> i32;
    pub fn chdir(p0: *const i8) -> i32;
    pub fn getcwd(p0: *mut i8, p1: usize) -> *mut i8;
    pub fn dup2(p0: i32, p1: i32) -> i32;
    pub fn fork() -> i32;
    pub fn isatty(p0: i32) -> i32;
    pub fn rmdir(p0: *const i8) -> i32;
    pub fn exp(p0: f64) -> f64;
    #[link_name = "log"]
    pub fn log_f64(p0: f64) -> f64;
    pub fn exp2(p0: f64) -> f64;
    #[link_name = "log2"]
    pub fn log2_f64(p0: f64) -> f64;
    pub fn nextafter(p0: f64, p1: f64) -> f64;
    pub fn memfd_create(p0: *const i8, p1: u32) -> i32;
    #[link_name = "poll"]
    pub fn __poll_alias(p0: *mut pollfd, p1: usize, p2: i32) -> i32;
    pub fn pthread_sigmask(p0: i32, p1: *const __sigset_t, p2: *mut __sigset_t) -> i32;
    pub fn pthread_kill(p0: usize, p1: i32) -> i32;
    #[link_name = "fgets"]
    pub fn __fgets_alias(p0: *mut i8, p1: i32, p2: *mut _IO_FILE) -> *mut i8;
    pub fn socket(p0: i32, p1: i32, p2: i32) -> i32;
    pub fn connect(p0: i32, p1: *const sockaddr, p2: u32) -> i32;
    pub fn mkdir(p0: *const i8, p1: u32) -> i32;
    pub fn waitpid(p0: i32, p1: *mut i32, p2: i32) -> i32;
    #[link_name = "_ZN4absl13base_internal19NominalCPUFrequencyEv"]
    pub fn NominalCPUFrequency() -> f64;
    #[link_name = "_ZN4absl18ThrowStdOutOfRangeEPKc"]
    pub fn ThrowStdOutOfRange(p0: *const i8) -> !;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_string_ref(
        p0: *const basic_string<i8>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEPKcNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_i8_ptr(p0: *const i8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEfNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_f32(p0: f32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEdNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_f64(p0: f64, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEhNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_u8(p0: u8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEtNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_u16(p0: u16, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEiNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_i32(p0: i32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEjNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_u32(p0: u32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEmNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_usize(p0: usize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZNK4absl19str_format_internal10Streamable5PrintERNSt4__Cr13basic_ostreamIcNS2_11char_traitsIcEEEE"]
    pub fn Print(p0: *const Streamable, p1: *mut ostream) -> *mut ostream;
    #[link_name = "_ZN4absl29SetMutexDeadlockDetectionModeENS_15OnDeadlockCycleE"]
    pub fn SetMutexDeadlockDetectionMode(p0: OnDeadlockCycle);
    pub fn SHA256_Init(p0: *mut sha256_state_st) -> i32;
    pub fn SHA256_Update(p0: *mut sha256_state_st, p1: *const rt::c_void, p2: usize) -> i32;
    pub fn SHA256_Final(p0: *mut u8, p1: *mut sha256_state_st) -> i32;
    pub fn SHA256(p0: *const u8, p1: usize, p2: *mut u8) -> *mut u8;
    pub fn udata_getRawMemory_78(p0: *const UDataMemory) -> *const rt::c_void;
    #[link_name = "_ZN6icu_7813BreakIterator18createWordInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn createWordInstance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator18createLineInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn createLineInstance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator23createCharacterInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn createCharacterInstance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator22createSentenceInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn createSentenceInstance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_788ByteSinkD1Ev"]
    pub fn icu_78_dtor_0db2e(p0: *mut ByteSink);
    #[link_name = "_ZN6icu_788ByteSink15GetAppendBufferEiiPciPi"]
    pub fn GetAppendBuffer(p0: *mut ByteSink, p1: i32, p2: i32, p3: *mut i8, p4: i32, p5: *mut i32) -> *mut i8;
    #[link_name = "_ZN6icu_788ByteSink5FlushEv"]
    pub fn icu_78_Flush(p0: *mut ByteSink);
    #[link_name = "_ZN6icu_7813LocaleBuilderC1Ev"]
    pub fn icu_78_ctor_00728(p0: *mut LocaleBuilder);
    #[link_name = "_ZN6icu_7813LocaleBuilderD1Ev"]
    pub fn icu_78_dtor_f008f(p0: *mut LocaleBuilder);
    #[link_name = "_ZN6icu_7813LocaleBuilder9setLocaleERKNS_6LocaleE"]
    pub fn setLocale(p0: *mut LocaleBuilder, p1: *const Locale) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder14setLanguageTagENS_11StringPieceE"]
    pub fn setLanguageTag(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder11setLanguageENS_11StringPieceE"]
    pub fn setLanguage(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder9setScriptENS_11StringPieceE"]
    pub fn setScript(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder9setRegionENS_11StringPieceE"]
    pub fn setRegion(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder10setVariantENS_11StringPieceE"]
    pub fn setVariant(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder23setUnicodeLocaleKeywordENS_11StringPieceES1_"]
    pub fn setUnicodeLocaleKeyword(p0: *mut LocaleBuilder, p1: StringPiece, p2: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder15clearExtensionsEv"]
    pub fn clearExtensions(p0: *mut LocaleBuilder) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder5buildER10UErrorCode"]
    pub fn build(p0: *mut Locale, p1: *mut LocaleBuilder, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcher6ResultD1Ev"]
    pub fn icu_78_dtor_db829(p0: *mut LocaleMatcher_Result_);
    #[link_name = "_ZNK6icu_7813LocaleMatcher6Result18makeResolvedLocaleER10UErrorCode"]
    pub fn makeResolvedLocale(p0: *mut Locale, p1: *const LocaleMatcher_Result_, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcher7BuilderD1Ev"]
    pub fn icu_78_dtor_25f6a(p0: *mut LocaleMatcher_Builder);
    #[link_name = "_ZN6icu_7813LocaleMatcher7Builder18addSupportedLocaleERKNS_6LocaleE"]
    pub fn addSupportedLocale(p0: *mut LocaleMatcher_Builder, p1: *const Locale) -> *mut LocaleMatcher_Builder;
    #[link_name = "_ZN6icu_7813LocaleMatcher7Builder16setDefaultLocaleEPKNS_6LocaleE"]
    pub fn setDefaultLocale(p0: *mut LocaleMatcher_Builder, p1: *const Locale) -> *mut LocaleMatcher_Builder;
    #[link_name = "_ZNK6icu_7813LocaleMatcher7Builder5buildER10UErrorCode"]
    pub fn build_const(p0: *mut LocaleMatcher, p1: *const LocaleMatcher_Builder, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcherD1Ev"]
    pub fn icu_78_dtor_d9943(p0: *mut LocaleMatcher);
    #[link_name = "_ZNK6icu_7813LocaleMatcher18getBestMatchResultERKNS_6LocaleER10UErrorCode"]
    pub fn getBestMatchResult(
        p0: *mut LocaleMatcher_Result_,
        p1: *const LocaleMatcher,
        p2: *const Locale,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7813LocaleMatcher18getBestMatchResultERNS_6Locale8IteratorER10UErrorCode"]
    pub fn getBestMatchResult_Iterator__ref(
        p0: *mut LocaleMatcher_Result_,
        p1: *const LocaleMatcher,
        p2: *mut Locale_Iterator_,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7818LocaleDisplayNames14createInstanceERKNS_6LocaleEP15UDisplayContexti"]
    pub fn createInstance_UDisplayContext_ptr(
        p0: *const Locale,
        p1: *mut UDisplayContext,
        p2: i32,
    ) -> *mut LocaleDisplayNames;
    #[link_name = "_ZN6icu_786LocaleC1Ev"]
    pub fn icu_78_ctor_d8abf(p0: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleC1EPKcS2_S2_S2_"]
    pub fn ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
        p0: *mut Locale,
        p1: *const i8,
        p2: *const i8,
        p3: *const i8,
        p4: *const i8,
    );
    #[link_name = "_ZN6icu_786LocaleC1ERKS0_"]
    pub fn icu_78_ctor_Locale_ref_4c688(p0: *mut Locale, p1: *const Locale);
    #[link_name = "_ZN6icu_786LocaleC1EOS0_"]
    pub fn icu_78_ctor_Locale_ref_dbbe4(p0: *mut Locale, p1: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleD1Ev"]
    pub fn icu_78_dtor_64fab(p0: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleaSERKS0_"]
    pub fn icu_78_op_assign_Locale_ref_38e3d(p0: *mut Locale, p1: *const Locale) -> *mut Locale;
    #[link_name = "_ZN6icu_786LocaleaSEOS0_"]
    pub fn icu_78_op_assign_Locale_ref_b9a73(p0: *mut Locale, p1: *mut Locale) -> *mut Locale;
    #[link_name = "_ZNK6icu_786LocaleeqERKS0_"]
    pub fn op_eq(p0: *const Locale, p1: *const Locale) -> bool;
    #[link_name = "_ZNK6icu_786Locale5cloneEv"]
    pub fn icu_78_clone_const_19204(p0: *const Locale) -> *mut Locale;
    #[link_name = "_ZN6icu_786Locale10setDefaultERKS0_R10UErrorCode"]
    pub fn setDefault(p0: *const Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale14forLanguageTagENS_11StringPieceER10UErrorCode"]
    pub fn forLanguageTag(p0: *mut Locale, p1: StringPiece, p2: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale13toLanguageTagERNS_8ByteSinkER10UErrorCode"]
    pub fn toLanguageTag(p0: *const Locale, p1: *mut ByteSink, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale14createFromNameEPKc"]
    pub fn createFromName(p0: *mut Locale, p1: *const i8);
    #[link_name = "_ZN6icu_786Locale15createCanonicalEPKc"]
    pub fn createCanonical(p0: *mut Locale, p1: *const i8);
    #[link_name = "_ZNK6icu_786Locale11getLanguageEv"]
    pub fn getLanguage(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale9getScriptEv"]
    pub fn getScript(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale10getCountryEv"]
    pub fn getCountry(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale10getVariantEv"]
    pub fn getVariant(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale7getNameEv"]
    pub fn icu_78_getName_const_1aa0f(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale11getBaseNameEv"]
    pub fn getBaseName(p0: *const Locale) -> *const i8;
    #[link_name = "_ZN6icu_786Locale16addLikelySubtagsER10UErrorCode"]
    pub fn addLikelySubtags(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale15minimizeSubtagsER10UErrorCode"]
    pub fn minimizeSubtags(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale12canonicalizeER10UErrorCode"]
    pub fn canonicalize(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale14createKeywordsER10UErrorCode"]
    pub fn createKeywords(p0: *const Locale, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZNK6icu_786Locale15getKeywordValueEPKcPciR10UErrorCode"]
    pub fn getKeywordValue(p0: *const Locale, p1: *const i8, p2: *mut i8, p3: i32, p4: *mut UErrorCode) -> i32;
    #[link_name = "_ZNK6icu_786Locale22getUnicodeKeywordValueENS_11StringPieceERNS_8ByteSinkER10UErrorCode"]
    pub fn getUnicodeKeywordValue(p0: *const Locale, p1: StringPiece, p2: *mut ByteSink, p3: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale22setUnicodeKeywordValueENS_11StringPieceES1_R10UErrorCode"]
    pub fn setUnicodeKeywordValue(p0: *mut Locale, p1: StringPiece, p2: StringPiece, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale13isRightToLeftEv"]
    pub fn isRightToLeft(p0: *const Locale) -> i8;
    #[link_name = "_ZN6icu_786Locale8IteratorD1Ev"]
    pub fn icu_78_dtor_8d272(p0: *mut Locale_Iterator_);
    #[link_name = "_ZN6icu_7811Normalizer211getInstanceEPKcS2_19UNormalization2ModeR10UErrorCode"]
    pub fn getInstance(
        p0: *const i8,
        p1: *const i8,
        p2: UNormalization2Mode,
        p3: *mut UErrorCode,
    ) -> *const Normalizer2;
    #[link_name = "_ZN6icu_7811StringPieceC1EPKc"]
    pub fn icu_78_ctor_i8_ptr_0e3bd(p0: *mut StringPiece, p1: *const i8);
    pub fn u_hasBinaryProperty_78(p0: i32, p1: UProperty) -> i8;
    pub fn u_isupper_78(p0: i32) -> i8;
    pub fn u_isalpha_78(p0: i32) -> i8;
    pub fn u_charType_78(p0: i32) -> i8;
    pub fn u_getPropertyName_78(p0: UProperty, p1: UPropertyNameChoice) -> *const i8;
    pub fn u_getPropertyEnum_78(p0: *const i8) -> UProperty;
    pub fn u_getPropertyValueName_78(p0: UProperty, p1: i32, p2: UPropertyNameChoice) -> *const i8;
    pub fn u_getPropertyValueEnum_78(p0: UProperty, p1: *const i8) -> i32;
    pub fn u_foldCase_78(p0: i32, p1: u32) -> i32;
    pub fn ucurr_getName_78(
        p0: *const u16,
        p1: *const i8,
        p2: UCurrNameStyle,
        p3: *mut i8,
        p4: *mut i32,
        p5: *mut UErrorCode,
    ) -> *const u16;
    pub fn ucurr_getDefaultFractionDigits_78(p0: *const u16, p1: *mut UErrorCode) -> i32;
    pub fn ucurr_openISOCurrencies_78(p0: u32, p1: *mut UErrorCode) -> *mut UEnumeration;
    pub fn udata_open_78(p0: *const i8, p1: *const i8, p2: *const i8, p3: *mut UErrorCode) -> *mut UDataMemory;
    pub fn udata_close_78(p0: *mut UDataMemory);
    pub fn udata_getMemory_78(p0: *mut UDataMemory) -> *const rt::c_void;
    pub fn udata_setCommonData_78(p0: *const rt::c_void, p1: *mut UErrorCode);
    pub fn udata_setFileAccess_78(p0: UDataFileAccess, p1: *mut UErrorCode);
    pub fn uenum_close_78(p0: *mut UEnumeration);
    pub fn uenum_next_78(p0: *mut UEnumeration, p1: *mut i32, p2: *mut UErrorCode) -> *const i8;
    pub fn uloc_openAvailableByType_78(p0: ULocAvailableType, p1: *mut UErrorCode) -> *mut UEnumeration;
    pub fn uloc_toUnicodeLocaleKey_78(p0: *const i8) -> *const i8;
    pub fn uloc_toUnicodeLocaleType_78(p0: *const i8, p1: *const i8) -> *const i8;
    pub fn uloc_toLegacyKey_78(p0: *const i8) -> *const i8;
    pub fn uloc_toLegacyType_78(p0: *const i8, p1: *const i8) -> *const i8;
    #[link_name = "_ZN6icu_7810UnicodeSetC1Eii"]
    pub fn ctor_i32_i32(p0: *mut UnicodeSet, p1: i32, p2: i32);
    #[link_name = "_ZN6icu_7810UnicodeSetC1ERKS0_"]
    pub fn icu_78_ctor_UnicodeSet_ref_8a0f8(p0: *mut UnicodeSet, p1: *const UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSet6freezeEv"]
    pub fn freeze(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet21applyIntPropertyValueE9UPropertyiR10UErrorCode"]
    pub fn applyIntPropertyValue(p0: *mut UnicodeSet, p1: UProperty, p2: i32, p3: *mut UErrorCode) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet4sizeEv"]
    pub fn icu_78_size_const(p0: *const UnicodeSet) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet7isEmptyEv"]
    pub fn isEmpty(p0: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet10hasStringsEv"]
    pub fn hasStrings(p0: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet8containsEi"]
    pub fn contains(p0: *const UnicodeSet, p1: i32) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet11containsAllERKS0_"]
    pub fn containsAll(p0: *const UnicodeSet, p1: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet12containsNoneERKS0_"]
    pub fn containsNone(p0: *const UnicodeSet, p1: *const UnicodeSet) -> i8;
    #[link_name = "_ZN6icu_7810UnicodeSet3addEii"]
    pub fn add_i32(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet10complementEv"]
    pub fn complement(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet6addAllERKS0_"]
    pub fn addAll(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9retainAllERKS0_"]
    pub fn retainAll(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet16removeAllStringsEv"]
    pub fn removeAllStrings(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    pub fn u_strlen_78(p0: *const u16) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString7indexOfEPKDsiiii"]
    pub fn indexOf(p0: *const UnicodeString, p1: *const u16, p2: i32, p3: i32, p4: i32, p5: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString14getChar32StartEi"]
    pub fn getChar32Start(p0: *const UnicodeString, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString13tempSubStringEii"]
    pub fn tempSubString(p0: *mut UnicodeString, p1: *const UnicodeString, p2: i32, p3: i32);
    #[link_name = "_ZNK6icu_7813UnicodeString6toUTF8ERNS_8ByteSinkE"]
    pub fn toUTF8(p0: *const UnicodeString, p1: *mut ByteSink);
    #[link_name = "_ZN6icu_7813UnicodeStringaSERKS0_"]
    pub fn icu_78_op_assign_UnicodeString_ref_5ecf9(
        p0: *mut UnicodeString,
        p1: *const UnicodeString,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeStringaSEOS0_"]
    pub fn icu_78_op_assign_UnicodeString_ref_c40d1(
        p0: *mut UnicodeString,
        p1: *mut UnicodeString,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString5setToEaNS_14ConstChar16PtrEi"]
    pub fn setTo(p0: *mut UnicodeString, p1: i8, p2: *mut ConstChar16Ptr, p3: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString10setToBogusEv"]
    pub fn setToBogus(p0: *mut UnicodeString);
    #[link_name = "_ZN6icu_7813UnicodeString6appendEi"]
    pub fn append(p0: *mut UnicodeString, p1: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString14findAndReplaceEiiRKS0_iiS2_ii"]
    pub fn findAndReplace(
        p0: *mut UnicodeString,
        p1: i32,
        p2: i32,
        p3: *const UnicodeString,
        p4: i32,
        p5: i32,
        p6: *const UnicodeString,
        p7: i32,
        p8: i32,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString19getTerminatedBufferEv"]
    pub fn getTerminatedBuffer(p0: *mut UnicodeString) -> *const u16;
    #[link_name = "_ZN6icu_7813UnicodeStringC1EDs"]
    pub fn ctor_u16(p0: *mut UnicodeString, p1: u16);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKDsi"]
    pub fn ctor_u16_ptr(p0: *mut UnicodeString, p1: *const u16, p2: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EaNS_14ConstChar16PtrEi"]
    pub fn ctor_i8(p0: *mut UnicodeString, p1: i8, p2: *mut ConstChar16Ptr, p3: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKciNS0_10EInvariantE"]
    pub fn ctor_i8_ptr_i32_EInvariant(p0: *mut UnicodeString, p1: *const i8, p2: i32, p3: UnicodeString_EInvariant);
    #[link_name = "_ZN6icu_7813UnicodeStringC1ERKS0_"]
    pub fn icu_78_ctor_UnicodeString_ref_9c910(p0: *mut UnicodeString, p1: *const UnicodeString);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EOS0_"]
    pub fn icu_78_ctor_UnicodeString_ref_6bcf6(p0: *mut UnicodeString, p1: *mut UnicodeString);
    #[link_name = "_ZNK6icu_7813UnicodeString5cloneEv"]
    pub fn icu_78_clone_const_6f61d(p0: *const UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_7813UnicodeString8doEqualsEPKDsi"]
    pub fn doEquals(p0: *const UnicodeString, p1: *const u16, p2: i32) -> i8;
    #[link_name = "_ZNK6icu_7813UnicodeString17doEqualsSubstringEiiPKDsii"]
    pub fn doEqualsSubstring(p0: *const UnicodeString, p1: i32, p2: i32, p3: *const u16, p4: i32, p5: i32) -> i8;
    #[link_name = "_ZNK6icu_7813UnicodeString9doIndexOfEDsii"]
    pub fn doIndexOf_u16(p0: *const UnicodeString, p1: u16, p2: i32, p3: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString9doIndexOfEiii"]
    pub fn doIndexOf(p0: *const UnicodeString, p1: i32, p2: i32, p3: i32) -> i32;
    #[link_name = "_ZN6icu_7813UnicodeString9doReplaceEiiPKDsii"]
    pub fn doReplace_u16_ptr(
        p0: *mut UnicodeString,
        p1: i32,
        p2: i32,
        p3: *const u16,
        p4: i32,
        p5: i32,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString9doReplaceEiiNSt4__Cr17basic_string_viewIDsNS1_11char_traitsIDsEEEE"]
    pub fn doReplace(
        p0: *mut UnicodeString,
        p1: i32,
        p2: i32,
        p3: basic_string_view<u16, char_traits_u16>,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendERKS0_ii"]
    pub fn doAppend_UnicodeString_ref(
        p0: *mut UnicodeString,
        p1: *const UnicodeString,
        p2: i32,
        p3: i32,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendEPKDsii"]
    pub fn doAppend_u16_ptr(p0: *mut UnicodeString, p1: *const u16, p2: i32, p3: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendENSt4__Cr17basic_string_viewIDsNS1_11char_traitsIDsEEEE"]
    pub fn doAppend(p0: *mut UnicodeString, p1: basic_string_view<u16, char_traits_u16>) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString7unBogusEv"]
    pub fn unBogus(p0: *mut UnicodeString);
    #[link_name = "_ZN6icu_787UMemorynwEm"]
    pub fn op_new(p0: usize) -> *mut rt::c_void;
    #[link_name = "_ZN6icu_787UMemorydlEPv"]
    pub fn op_delete(p0: *mut rt::c_void);
    pub fn ures_open_78(p0: *const i8, p1: *const i8, p2: *mut UErrorCode) -> *mut UResourceBundle;
    pub fn ures_close_78(p0: *mut UResourceBundle);
    pub fn ures_getByKey_78(
        p0: *const UResourceBundle,
        p1: *const i8,
        p2: *mut UResourceBundle,
        p3: *mut UErrorCode,
    ) -> *mut UResourceBundle;
    #[link_name = "_ZN6icu_7818UnicodeSetIteratorC1ERKNS_10UnicodeSetE"]
    pub fn icu_78_ctor_UnicodeSet_ref_5b1ac(p0: *mut UnicodeSetIterator, p1: *const UnicodeSet);
    #[link_name = "_ZN6icu_7818UnicodeSetIteratorD1Ev"]
    pub fn icu_78_dtor_48e02(p0: *mut UnicodeSetIterator);
    #[link_name = "_ZN6icu_7818UnicodeSetIterator9getStringEv"]
    pub fn getString(p0: *mut UnicodeSetIterator) -> *const UnicodeString;
    #[link_name = "_ZN6icu_7818UnicodeSetIterator4nextEv"]
    pub fn next(p0: *mut UnicodeSetIterator) -> i8;
    pub fn u_strcmp_78(p0: *const u16, p1: *const u16) -> i32;
    pub fn u_strToUpper_78(p0: *mut u16, p1: i32, p2: *const u16, p3: i32, p4: *const i8, p5: *mut UErrorCode) -> i32;
    pub fn u_strToLower_78(p0: *mut u16, p1: i32, p2: *const u16, p3: i32, p4: *const i8, p5: *mut UErrorCode) -> i32;
    #[link_name = "_ZN6icu_788Calendar14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn icu_78_createInstance_Locale_ref_UErrorCode_ref_4e055(
        p0: *const Locale,
        p1: *mut UErrorCode,
    ) -> *mut Calendar;
    #[link_name = "_ZN6icu_788Calendar14createInstanceEPNS_8TimeZoneERKNS_6LocaleER10UErrorCode"]
    pub fn createInstance_TimeZone_ptr(p0: *mut TimeZone, p1: *const Locale, p2: *mut UErrorCode) -> *mut Calendar;
    #[link_name = "_ZN6icu_788Calendar25getKeywordValuesForLocaleEPKcRKNS_6LocaleEaR10UErrorCode"]
    pub fn icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_3051f(
        p0: *const i8,
        p1: *const Locale,
        p2: i8,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788Calendar11setTimeZoneERKNS_8TimeZoneE"]
    pub fn setTimeZone(p0: *mut Calendar, p1: *const TimeZone);
    #[link_name = "_ZNK6icu_788Calendar11getTimeZoneEv"]
    pub fn getTimeZone(p0: *const Calendar) -> *const TimeZone;
    #[link_name = "_ZNK6icu_788Calendar17getFirstDayOfWeekEv"]
    pub fn getFirstDayOfWeek(p0: *const Calendar) -> Calendar_EDaysOfWeek;
    #[link_name = "_ZN6icu_788Calendar15setTimeInMillisEdR10UErrorCode"]
    pub fn setTimeInMillis(p0: *mut Calendar, p1: f64, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_788Collator14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn icu_78_createInstance_Locale_ref_UErrorCode_ref_d99af(
        p0: *const Locale,
        p1: *mut UErrorCode,
    ) -> *mut Collator;
    #[link_name = "_ZN6icu_788Collator19getAvailableLocalesERi"]
    pub fn getAvailableLocales(p0: *mut i32) -> *const Locale;
    #[link_name = "_ZN6icu_788Collator16getKeywordValuesEPKcR10UErrorCode"]
    pub fn getKeywordValues(p0: *const i8, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788Collator25getKeywordValuesForLocaleEPKcRKNS_6LocaleEaR10UErrorCode"]
    pub fn icu_78_getKeywordValuesForLocale_i8_ptr_Locale_ref_i8_UErrorCode_ref_8f2b3(
        p0: *const i8,
        p1: *const Locale,
        p2: i8,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7812CurrencyUnitC1ENS_14ConstChar16PtrER10UErrorCode"]
    pub fn ctor_ConstChar16Ptr(p0: *mut CurrencyUnit, p1: *mut ConstChar16Ptr, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7812CurrencyUnitD1Ev"]
    pub fn icu_78_dtor_007ec(p0: *mut CurrencyUnit);
    #[link_name = "_ZNK6icu_7810DateFormat6formatEdRNS_13UnicodeStringEPNS_21FieldPositionIteratorER10UErrorCode"]
    pub fn format_FieldPositionIterator_ptr(
        p0: *const DateFormat,
        p1: f64,
        p2: *mut UnicodeString,
        p3: *mut FieldPositionIterator,
        p4: *mut UErrorCode,
    ) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_7810DateFormat6formatEdRNS_13UnicodeStringE"]
    pub fn format(p0: *const DateFormat, p1: f64, p2: *mut UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7810DateFormat18createTimeInstanceENS0_6EStyleERKNS_6LocaleE"]
    pub fn createTimeInstance(p0: DateFormat_EStyle, p1: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat18createDateInstanceENS0_6EStyleERKNS_6LocaleE"]
    pub fn createDateInstance(p0: DateFormat_EStyle, p1: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat22createDateTimeInstanceENS0_6EStyleES1_RKNS_6LocaleE"]
    pub fn createDateTimeInstance(p0: DateFormat_EStyle, p1: DateFormat_EStyle, p2: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat25createInstanceForSkeletonERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn createInstanceForSkeleton(
        p0: *const UnicodeString,
        p1: *const Locale,
        p2: *mut UErrorCode,
    ) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7813DecimalFormat24setMinimumGroupingDigitsEi"]
    pub fn setMinimumGroupingDigits(p0: *mut DecimalFormat, p1: i32);
    #[link_name = "_ZN6icu_7813DecimalFormat16getStaticClassIDEv"]
    pub fn icu_78_getStaticClassID_e8ac7() -> *mut rt::c_void;
    #[link_name = "_ZN6icu_7817DateFormatSymbolsC1ERKNS_6LocaleER10UErrorCode"]
    pub fn ctor_Locale_ref_UErrorCode_ref(p0: *mut DateFormatSymbols, p1: *const Locale, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7817DateFormatSymbolsD1Ev"]
    pub fn icu_78_dtor_f0315(p0: *mut DateFormatSymbols);
    #[link_name = "_ZNK6icu_7817DateFormatSymbols22getTimeSeparatorStringERNS_13UnicodeStringE"]
    pub fn getTimeSeparatorString(p0: *const DateFormatSymbols, p1: *mut UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7821FormattedDateIntervalD1Ev"]
    pub fn icu_78_dtor_6ac83(p0: *mut FormattedDateInterval);
    #[link_name = "_ZN6icu_7818DateIntervalFormat14createInstanceERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn createInstance_UnicodeString_ref(
        p0: *const UnicodeString,
        p1: *const Locale,
        p2: *mut UErrorCode,
    ) -> *mut DateIntervalFormat;
    #[link_name = "_ZNK6icu_7818DateIntervalFormat13formatToValueERNS_8CalendarES2_R10UErrorCode"]
    pub fn formatToValue(
        p0: *mut FormattedDateInterval,
        p1: *const DateIntervalFormat,
        p2: *mut Calendar,
        p3: *mut Calendar,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn icu_78_createInstance_Locale_ref_UErrorCode_ref_b0f42(
        p0: *const Locale,
        p1: *mut UErrorCode,
    ) -> *mut DateTimePatternGenerator;
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator5cloneEv"]
    pub fn icu_78_clone_const_6ddd9(p0: *const DateTimePatternGenerator) -> *mut DateTimePatternGenerator;
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator17staticGetSkeletonERKNS_13UnicodeStringER10UErrorCode"]
    pub fn staticGetSkeleton(p0: *mut UnicodeString, p1: *const UnicodeString, p2: *mut UErrorCode);
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator19getFieldDisplayNameE21UDateTimePatternField23UDateTimePGDisplayWidth"]
    pub fn getFieldDisplayName(
        p0: *mut UnicodeString,
        p1: *const DateTimePatternGenerator,
        p2: UDateTimePatternField,
        p3: UDateTimePGDisplayWidth,
    );
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator14getBestPatternERKNS_13UnicodeStringE28UDateTimePatternMatchOptionsR10UErrorCode"]
    pub fn getBestPattern(
        p0: *mut UnicodeString,
        p1: *mut DateTimePatternGenerator,
        p2: *const UnicodeString,
        p3: UDateTimePatternMatchOptions,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator19getDefaultHourCycleER10UErrorCode"]
    pub fn getDefaultHourCycle(p0: *const DateTimePatternGenerator, p1: *mut UErrorCode) -> UDateFormatHourCycle;
    #[link_name = "_ZN6icu_7813FieldPositionD1Ev"]
    pub fn icu_78_dtor_541b7(p0: *mut FieldPosition);
    #[link_name = "_ZN6icu_7811FormattableC1Ev"]
    pub fn icu_78_ctor_d25a7(p0: *mut Formattable);
    #[link_name = "_ZN6icu_7811FormattableC1Ed"]
    pub fn icu_78_ctor_f64(p0: *mut Formattable, p1: f64);
    #[link_name = "_ZN6icu_7811FormattableC1ENS_11StringPieceER10UErrorCode"]
    pub fn ctor_StringPiece(p0: *mut Formattable, p1: StringPiece, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7811FormattableC1ERKS0_"]
    pub fn ctor_Formattable_ref(p0: *mut Formattable, p1: *const Formattable);
    #[link_name = "_ZN6icu_7811FormattableaSERKS0_"]
    pub fn op_assign_Formattable_ref(p0: *mut Formattable, p1: *const Formattable) -> *mut Formattable;
    #[link_name = "_ZN6icu_7811FormattableD1Ev"]
    pub fn icu_78_dtor_ea704(p0: *mut Formattable);
    #[link_name = "_ZN6icu_786number15FormattedNumberC1EOS1_"]
    pub fn ctor_FormattedNumber_ref(p0: *mut FormattedNumber, p1: *mut FormattedNumber);
    #[link_name = "_ZN6icu_786number15FormattedNumberD1Ev"]
    pub fn number_dtor_26296(p0: *mut FormattedNumber);
    #[link_name = "_ZN6icu_786number15FormattedNumberaSEOS1_"]
    pub fn op_assign_FormattedNumber_ref(p0: *mut FormattedNumber, p1: *mut FormattedNumber) -> *mut FormattedNumber;
    #[link_name = "_ZN6icu_7824ConstrainedFieldPositionC1Ev"]
    pub fn icu_78_ctor_c9fb0(p0: *mut ConstrainedFieldPosition);
    #[link_name = "_ZN6icu_7824ConstrainedFieldPositionD1Ev"]
    pub fn icu_78_dtor_93c83(p0: *mut ConstrainedFieldPosition);
    #[link_name = "_ZN6icu_7824ConstrainedFieldPosition17constrainCategoryEi"]
    pub fn constrainCategory(p0: *mut ConstrainedFieldPosition, p1: i32);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorD1Ev"]
    pub fn icu_78_dtor_dc434(p0: *mut FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorC1Ev"]
    pub fn icu_78_ctor_c9646(p0: *mut FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorC1ERKS0_"]
    pub fn ctor_FieldPositionIterator_ref(p0: *mut FieldPositionIterator, p1: *const FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIterator4nextERNS_13FieldPositionE"]
    pub fn next_FieldPosition_ref(p0: *mut FieldPositionIterator, p1: *mut FieldPosition) -> i8;
    #[link_name = "_ZN6icu_7817GregorianCalendar18setGregorianChangeEdR10UErrorCode"]
    pub fn setGregorianChange(p0: *mut GregorianCalendar, p1: f64, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7817GregorianCalendar16getStaticClassIDEv"]
    pub fn icu_78_getStaticClassID_f355d() -> *mut rt::c_void;
    #[link_name = "_ZN6icu_7813FormattedListD1Ev"]
    pub fn icu_78_dtor_89917(p0: *mut FormattedList);
    #[link_name = "_ZN6icu_7813ListFormatter14createInstanceERKNS_6LocaleE18UListFormatterType19UListFormatterWidthR10UErrorCode"]
    pub fn createInstance_UListFormatterType(
        p0: *const Locale,
        p1: UListFormatterType,
        p2: UListFormatterWidth,
        p3: *mut UErrorCode,
    ) -> *mut ListFormatter;
    #[link_name = "_ZNK6icu_7813ListFormatter20formatStringsToValueEPKNS_13UnicodeStringEiR10UErrorCode"]
    pub fn formatStringsToValue(
        p0: *mut FormattedList,
        p1: *const ListFormatter,
        p2: *const UnicodeString,
        p3: i32,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7811MeasureUnitC1Ev"]
    pub fn icu_78_ctor_b53b6(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnitC1ERKS0_"]
    pub fn ctor_MeasureUnit_ref(p0: *mut MeasureUnit, p1: *const MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnitaSERKS0_"]
    pub fn icu_78_op_assign_MeasureUnit_ref_2ac2e(p0: *mut MeasureUnit, p1: *const MeasureUnit) -> *mut MeasureUnit;
    #[link_name = "_ZN6icu_7811MeasureUnitaSEOS0_"]
    pub fn icu_78_op_assign_MeasureUnit_ref_d0cda(p0: *mut MeasureUnit, p1: *mut MeasureUnit) -> *mut MeasureUnit;
    #[link_name = "_ZN6icu_7811MeasureUnitD1Ev"]
    pub fn icu_78_dtor_b2a7c(p0: *mut MeasureUnit);
    #[link_name = "_ZNK6icu_7811MeasureUniteqERKNS_7UObjectE"]
    pub fn op_eq_UObject_ref(p0: *const MeasureUnit, p1: *const UObject) -> bool;
    #[link_name = "_ZNK6icu_7811MeasureUnit7getTypeEv"]
    pub fn getType(p0: *const MeasureUnit) -> *const i8;
    #[link_name = "_ZNK6icu_7811MeasureUnit10getSubtypeEv"]
    pub fn getSubtype(p0: *const MeasureUnit) -> *const i8;
    #[link_name = "_ZN6icu_7811MeasureUnit12getAvailableEPS0_iR10UErrorCode"]
    pub fn getAvailable(p0: *mut MeasureUnit, p1: i32, p2: *mut UErrorCode) -> i32;
    #[link_name = "_ZN6icu_7811MeasureUnit10getPercentEv"]
    pub fn getPercent(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit6getDayEv"]
    pub fn getDay(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getHourEv"]
    pub fn getHour(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit14getMicrosecondEv"]
    pub fn getMicrosecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit14getMillisecondEv"]
    pub fn getMillisecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit9getMinuteEv"]
    pub fn getMinute(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit8getMonthEv"]
    pub fn getMonth(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit13getNanosecondEv"]
    pub fn getNanosecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit9getSecondEv"]
    pub fn getSecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getWeekEv"]
    pub fn getWeek(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getYearEv"]
    pub fn getYear(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_786number8Notation10scientificEv"]
    pub fn scientific() -> ScientificNotation;
    #[link_name = "_ZN6icu_786number8Notation11engineeringEv"]
    pub fn engineering() -> ScientificNotation;
    #[link_name = "_ZN6icu_786number8Notation12compactShortEv"]
    pub fn compactShort() -> Notation;
    #[link_name = "_ZN6icu_786number8Notation11compactLongEv"]
    pub fn compactLong() -> Notation;
    #[link_name = "_ZN6icu_786number8Notation6simpleEv"]
    pub fn simple() -> Notation;
    #[link_name = "_ZN6icu_786number9Precision9unlimitedEv"]
    pub fn unlimited() -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision14minMaxFractionEii"]
    pub fn minMaxFraction(p0: i32, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision23minMaxSignificantDigitsEii"]
    pub fn minMaxSignificantDigits(p0: i32, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision14incrementExactEms"]
    pub fn incrementExact(p0: usize, p1: i16) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number9Precision19trailingZeroDisplayE26UNumberTrailingZeroDisplay"]
    pub fn trailingZeroDisplay(p0: *const Precision, p1: UNumberTrailingZeroDisplay) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number17FractionPrecision21withSignificantDigitsEii23UNumberRoundingPriority"]
    pub fn withSignificantDigits(
        p0: *const FractionPrecision,
        p1: i32,
        p2: i32,
        p3: UNumberRoundingPriority,
    ) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number18IncrementPrecision15withMinFractionEi"]
    pub fn withMinFraction(p0: *const IncrementPrecision, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number12IntegerWidth10zeroFillToEi"]
    pub fn zeroFillTo(p0: i32) -> rt::Words<u64, u64>;
    #[link_name = "_ZN6icu_786number5Scale10powerOfTenEi"]
    pub fn powerOfTen(p0: *mut Scale, p1: i32);
    #[link_name = "_ZN6icu_786number5ScaleD1Ev"]
    pub fn number_dtor_32e9e(p0: *mut Scale);
    #[link_name = "_ZN6icu_786number4impl10StringPropD1Ev"]
    pub fn impl__dtor_1d460(p0: *mut StringProp);
    #[link_name = "_ZN6icu_786number4impl14SymbolsWrapperD1Ev"]
    pub fn impl__dtor_b977b(p0: *mut SymbolsWrapper);
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE8notationERKNS0_8NotationE"]
    pub fn notation(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Notation,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE4unitERKNS_11MeasureUnitE"]
    pub fn number_unit_MeasureUnit_ref_const_7974c(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE4unitERKNS_11MeasureUnitE"]
    pub fn number_unit_MeasureUnit_ref_const_380e8(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE7perUnitERKNS_11MeasureUnitE"]
    pub fn perUnit(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE9precisionERKNS0_9PrecisionE"]
    pub fn number_precision_Precision_ref_const_bb2c0(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const Precision,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE9precisionERKNS0_9PrecisionE"]
    pub fn number_precision_Precision_ref_const_fe53b(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Precision,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn roundingMode_const(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn number_roundingMode_UNumberFormatRoundingMode_edb64(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn number_roundingMode_UNumberFormatRoundingMode_daca7(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn number_grouping_UNumberGroupingStrategy_const_a1359(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn number_grouping_UNumberGroupingStrategy_const_fc6bf(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn grouping(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12integerWidthERKNS0_12IntegerWidthE"]
    pub fn number_integerWidth_IntegerWidth_ref_const_6e617(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const IntegerWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12integerWidthERKNS0_12IntegerWidthE"]
    pub fn number_integerWidth_IntegerWidth_ref_const_d7a4d(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const IntegerWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12adoptSymbolsEPNS_15NumberingSystemE"]
    pub fn number_adoptSymbols_NumberingSystem_ptr_const_25906(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *mut NumberingSystem,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12adoptSymbolsEPNS_15NumberingSystemE"]
    pub fn number_adoptSymbols_NumberingSystem_ptr_const_89a44(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *mut NumberingSystem,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE9unitWidthE16UNumberUnitWidth"]
    pub fn unitWidth_const(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberUnitWidth,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE9unitWidthE16UNumberUnitWidth"]
    pub fn unitWidth(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberUnitWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE4signE18UNumberSignDisplay"]
    pub fn number_sign_UNumberSignDisplay_const_3d2f1(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberSignDisplay,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE4signE18UNumberSignDisplay"]
    pub fn number_sign_UNumberSignDisplay_const_462db(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberSignDisplay,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE5scaleERKNS0_5ScaleE"]
    pub fn scale_const(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const Scale,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE5scaleERKNS0_5ScaleE"]
    pub fn scale(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Scale,
    );
    #[link_name = "_ZNK6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE10toSkeletonER10UErrorCode"]
    pub fn toSkeleton(
        p0: *mut UnicodeString,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *mut UErrorCode,
    );
    #[link_name = "_ZNKR6icu_786number26UnlocalizedNumberFormatter6localeERKNS_6LocaleE"]
    pub fn locale_const(p0: *mut LocalizedNumberFormatter, p1: *const UnlocalizedNumberFormatter, p2: *const Locale);
    #[link_name = "_ZNO6icu_786number26UnlocalizedNumberFormatter6localeERKNS_6LocaleE"]
    pub fn number_locale_Locale_ref_e3f7c(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut UnlocalizedNumberFormatter,
        p2: *const Locale,
    );
    #[link_name = "_ZN6icu_786number26UnlocalizedNumberFormatteraSEOS1_"]
    pub fn op_assign_UnlocalizedNumberFormatter_ref(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut UnlocalizedNumberFormatter,
    ) -> *mut UnlocalizedNumberFormatter;
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter9formatIntElR10UErrorCode"]
    pub fn formatInt(p0: *mut FormattedNumber, p1: *const LocalizedNumberFormatter, p2: isize, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter12formatDoubleEdR10UErrorCode"]
    pub fn formatDouble(p0: *mut FormattedNumber, p1: *const LocalizedNumberFormatter, p2: f64, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter13formatDecimalENS_11StringPieceER10UErrorCode"]
    pub fn formatDecimal(
        p0: *mut FormattedNumber,
        p1: *const LocalizedNumberFormatter,
        p2: StringPiece,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterC1ERKS1_"]
    pub fn number_ctor_LocalizedNumberFormatter_ref_e0363(
        p0: *mut LocalizedNumberFormatter,
        p1: *const LocalizedNumberFormatter,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterC1EOS1_"]
    pub fn number_ctor_LocalizedNumberFormatter_ref_998b0(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut LocalizedNumberFormatter,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatteraSEOS1_"]
    pub fn op_assign_LocalizedNumberFormatter_ref(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut LocalizedNumberFormatter,
    ) -> *mut LocalizedNumberFormatter;
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterD1Ev"]
    pub fn number_dtor_cb80a(p0: *mut LocalizedNumberFormatter);
    #[link_name = "_ZN6icu_786number15NumberFormatter11forSkeletonERKNS_13UnicodeStringER11UParseErrorR10UErrorCode"]
    pub fn forSkeleton(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const UnicodeString,
        p2: *mut UParseError,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNO6icu_786number28NumberRangeFormatterSettingsINS0_31UnlocalizedNumberRangeFormatterEE19numberFormatterBothEONS0_26UnlocalizedNumberFormatterE"]
    pub fn numberFormatterBoth(
        p0: *mut UnlocalizedNumberRangeFormatter,
        p1: *mut NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
        p2: *mut UnlocalizedNumberFormatter,
    );
    #[link_name = "_ZNO6icu_786number31UnlocalizedNumberRangeFormatter6localeERKNS_6LocaleE"]
    pub fn number_locale_Locale_ref_7b543(
        p0: *mut LocalizedNumberRangeFormatter,
        p1: *mut UnlocalizedNumberRangeFormatter,
        p2: *const Locale,
    );
    #[link_name = "_ZNK6icu_786number29LocalizedNumberRangeFormatter22formatFormattableRangeERKNS_11FormattableES4_R10UErrorCode"]
    pub fn formatFormattableRange(
        p0: *mut FormattedNumberRange,
        p1: *const LocalizedNumberRangeFormatter,
        p2: *const Formattable,
        p3: *const Formattable,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_786number29LocalizedNumberRangeFormatterC1ERKS1_"]
    pub fn ctor_LocalizedNumberRangeFormatter_ref(
        p0: *mut LocalizedNumberRangeFormatter,
        p1: *const LocalizedNumberRangeFormatter,
    );
    #[link_name = "_ZN6icu_786number29LocalizedNumberRangeFormatterD1Ev"]
    pub fn number_dtor_d4274(p0: *mut LocalizedNumberRangeFormatter);
    #[link_name = "_ZN6icu_786number20FormattedNumberRangeC1EOS1_"]
    pub fn ctor_FormattedNumberRange_ref(p0: *mut FormattedNumberRange, p1: *mut FormattedNumberRange);
    #[link_name = "_ZN6icu_786number20FormattedNumberRangeD1Ev"]
    pub fn number_dtor_86a19(p0: *mut FormattedNumberRange);
    #[link_name = "_ZN6icu_7812NumberFormat14createInstanceERKNS_6LocaleE18UNumberFormatStyleR10UErrorCode"]
    pub fn createInstance_UNumberFormatStyle(
        p0: *const Locale,
        p1: UNumberFormatStyle,
        p2: *mut UErrorCode,
    ) -> *mut NumberFormat;
    #[link_name = "_ZN6icu_7815NumberingSystem14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn icu_78_createInstance_Locale_ref_UErrorCode_ref_aa568(
        p0: *const Locale,
        p1: *mut UErrorCode,
    ) -> *mut NumberingSystem;
    #[link_name = "_ZN6icu_7815NumberingSystem17getAvailableNamesER10UErrorCode"]
    pub fn getAvailableNames(p0: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7815NumberingSystem20createInstanceByNameEPKcR10UErrorCode"]
    pub fn createInstanceByName(p0: *const i8, p1: *mut UErrorCode) -> *mut NumberingSystem;
    #[link_name = "_ZNK6icu_7815NumberingSystem7getNameEv"]
    pub fn icu_78_getName_const_da6f2(p0: *const NumberingSystem) -> *const i8;
    #[link_name = "_ZNK6icu_7815NumberingSystem13isAlgorithmicEv"]
    pub fn isAlgorithmic(p0: *const NumberingSystem) -> i8;
    #[link_name = "_ZN6icu_7811PluralRules9forLocaleERKNS_6LocaleE11UPluralTypeR10UErrorCode"]
    pub fn forLocale(p0: *const Locale, p1: UPluralType, p2: *mut UErrorCode) -> *mut PluralRules;
    #[link_name = "_ZN6icu_7811PluralRules19getAvailableLocalesER10UErrorCode"]
    pub fn getAvailableLocales_UErrorCode_ref(p0: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZNK6icu_7811PluralRules6selectERKNS_6number15FormattedNumberER10UErrorCode"]
    pub fn select(p0: *mut UnicodeString, p1: *const PluralRules, p2: *const FormattedNumber, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_7811PluralRules6selectERKNS_6number20FormattedNumberRangeER10UErrorCode"]
    pub fn select_FormattedNumberRange_ref(
        p0: *mut UnicodeString,
        p1: *const PluralRules,
        p2: *const FormattedNumberRange,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7811PluralRules11getKeywordsER10UErrorCode"]
    pub fn getKeywords(p0: *const PluralRules, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7825FormattedRelativeDateTimeD1Ev"]
    pub fn icu_78_dtor_f4fdd(p0: *mut FormattedRelativeDateTime);
    #[link_name = "_ZN6icu_7825RelativeDateTimeFormatterC1ERKNS_6LocaleEPNS_12NumberFormatE35UDateRelativeDateTimeFormatterStyle15UDisplayContextR10UErrorCode"]
    pub fn ctor_Locale_ref_NumberFormat_ptr_UDateRelativeDateTi(
        p0: *mut RelativeDateTimeFormatter,
        p1: *const Locale,
        p2: *mut NumberFormat,
        p3: UDateRelativeDateTimeFormatterStyle,
        p4: UDisplayContext,
        p5: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter20formatNumericToValueEd21URelativeDateTimeUnitR10UErrorCode"]
    pub fn formatNumericToValue(
        p0: *mut FormattedRelativeDateTime,
        p1: *const RelativeDateTimeFormatter,
        p2: f64,
        p3: URelativeDateTimeUnit,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter13formatToValueEd21URelativeDateTimeUnitR10UErrorCode"]
    pub fn formatToValue_f64(
        p0: *mut FormattedRelativeDateTime,
        p1: *const RelativeDateTimeFormatter,
        p2: f64,
        p3: URelativeDateTimeUnit,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter14getFormatStyleEv"]
    pub fn getFormatStyle(p0: *const RelativeDateTimeFormatter) -> UDateRelativeDateTimeFormatterStyle;
    #[link_name = "_ZN6icu_7816SimpleDateFormatC1ERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn ctor_UnicodeString_ref_Locale_ref_UErrorCode_ref(
        p0: *mut SimpleDateFormat,
        p1: *const UnicodeString,
        p2: *const Locale,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7816SimpleDateFormat15getSmpFmtLocaleEv"]
    pub fn getSmpFmtLocale(p0: *const SimpleDateFormat) -> *const Locale;
    #[link_name = "_ZN6icu_788TimeZone6getGMTEv"]
    pub fn getGMT() -> *const TimeZone;
    #[link_name = "_ZN6icu_788TimeZone14createTimeZoneERKNS_13UnicodeStringE"]
    pub fn createTimeZone(p0: *const UnicodeString) -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone27createTimeZoneIDEnumerationE19USystemTimeZoneTypePKcPKiR10UErrorCode"]
    pub fn createTimeZoneIDEnumeration(
        p0: USystemTimeZoneType,
        p1: *const i8,
        p2: *const i32,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788TimeZone17createEnumerationEv"]
    pub fn createEnumeration() -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788TimeZone18detectHostTimeZoneEv"]
    pub fn detectHostTimeZone() -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone13createDefaultEv"]
    pub fn createDefault() -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone12adoptDefaultEPS0_"]
    pub fn adoptDefault(p0: *mut TimeZone);
    #[link_name = "_ZN6icu_788TimeZone14getCanonicalIDERKNS_13UnicodeStringERS1_R10UErrorCode"]
    pub fn getCanonicalID(p0: *const UnicodeString, p1: *mut UnicodeString, p2: *mut UErrorCode) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_788TimeZone14getDisplayNameEaNS0_12EDisplayTypeERNS_13UnicodeStringE"]
    pub fn getDisplayName(
        p0: *const TimeZone,
        p1: i8,
        p2: TimeZone_EDisplayType,
        p3: *mut UnicodeString,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7818TimeZoneTransitionC1Ev"]
    pub fn icu_78_ctor_4f8e5(p0: *mut TimeZoneTransition);
    #[link_name = "_ZN6icu_7818TimeZoneTransitionD1Ev"]
    pub fn icu_78_dtor_8918d(p0: *mut TimeZoneTransition);
    #[link_name = "_ZNK6icu_7818TimeZoneTransition7getTimeEv"]
    pub fn getTime(p0: *const TimeZoneTransition) -> f64;
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIddEEPdEEvT0_S5_T_"]
    pub fn __sort___less_f64_ref_f64_ptr(p0: *mut f64, p1: *mut f64, p2: *mut __Cr___less_a4035<f64>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIffEEPfEEvT0_S5_T_"]
    pub fn __sort___less_f32_ref_f32_ptr(p0: *mut f32, p1: *mut f32, p2: *mut __Cr___less_a4035<f32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIiiEEPiEEvT0_S5_T_"]
    pub fn __sort___less_i32_ref_i32_ptr(p0: *mut i32, p1: *mut i32, p2: *mut __Cr___less_a4035<i32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIllEEPlEEvT0_S5_T_"]
    pub fn __sort___less_isize_ref_isize_ptr(p0: *mut isize, p1: *mut isize, p2: *mut __Cr___less_a4035<isize>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIssEEPsEEvT0_S5_T_"]
    pub fn __sort___less_i16_ref_i16_ptr(p0: *mut i16, p1: *mut i16, p2: *mut __Cr___less_a4035<i16>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIaaEEPaEEvT0_S5_T_"]
    pub fn __Cr___sort___less_i8_ref_i8_ptr_i8_ptr_i8_ptr___less_i8_ref_833_e433b(
        p0: *mut i8,
        p1: *mut i8,
        p2: *mut __Cr___less_a4035<i8>,
    );
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIhhEEPhEEvT0_S5_T_"]
    pub fn __sort___less_u8_ref_u8_ptr(p0: *mut u8, p1: *mut u8, p2: *mut __Cr___less_a4035<u8>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIjjEEPjEEvT0_S5_T_"]
    pub fn __sort___less_u32_ref_u32_ptr(p0: *mut u32, p1: *mut u32, p2: *mut __Cr___less_a4035<u32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessImmEEPmEEvT0_S5_T_"]
    pub fn __sort___less_usize_ref_usize_ptr(p0: *mut usize, p1: *mut usize, p2: *mut __Cr___less_a4035<usize>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIttEEPtEEvT0_S5_T_"]
    pub fn __sort___less_u16_ref_u16_ptr(p0: *mut u16, p1: *mut u16, p2: *mut __Cr___less_a4035<u16>);
    #[link_name = "_ZSt9terminatev"]
    pub fn terminate() -> !;
    #[link_name = "_ZNKSt4__Cr6locale4nameEv"]
    pub fn name(p0: *mut basic_string<i8>, p1: *const locale);
    pub fn log10(p0: f64) -> f64;
    pub fn nextafterf(p0: f32, p1: f32) -> f32;
    #[link_name = "_ZNSt4__Cr19__shared_weak_count4lockEv"]
    pub fn __Cr_lock_ee4ed(p0: *mut __shared_weak_count) -> *mut __shared_weak_count;
    #[link_name = "_ZNSt4__Cr8__sp_mut4lockEv"]
    pub fn __Cr_lock_589e5(p0: *mut __sp_mut);
    #[link_name = "_ZNSt4__Cr8__sp_mut6unlockEv"]
    pub fn __Cr_unlock_0c795(p0: *mut __sp_mut);
    #[link_name = "_ZNSt4__Cr12__get_sp_mutEPKv"]
    pub fn __get_sp_mut(p0: *const rt::c_void) -> *mut __sp_mut;
    #[link_name = "_ZNSt4__Cr5mutex4lockEv"]
    pub fn __Cr_lock_9ca98(p0: *mut mutex);
    #[link_name = "_ZNSt4__Cr5mutex6unlockEv"]
    pub fn __Cr_unlock_79ec7(p0: *mut mutex);
    #[link_name = "_ZNSt4__Cr20__throw_system_errorEiPKc"]
    pub fn __throw_system_error(p0: i32, p1: *const i8) -> !;
    #[link_name = "_ZNSt4__Cr11this_thread9sleep_forERKNS_6chrono8durationIxNS_5ratioILl1ELl1000000000EEEEE"]
    pub fn sleep_for(p0: *const nanoseconds);
    #[link_name = "_ZNSt4__Cr19__thread_local_dataEv"]
    pub fn __thread_local_data() -> *mut __thread_specific_ptr___thread_struct;
    #[link_name = "_ZNSt4__Cr15__thread_structC1Ev"]
    pub fn __Cr_ctor_93477(p0: *mut __thread_struct);
    #[link_name = "_ZNSt4__Cr15__thread_structD1Ev"]
    pub fn __Cr_dtor_2cf9a(p0: *mut __thread_struct);
    #[link_name = "_ZNSt4__Cr6threadD1Ev"]
    pub fn __Cr_dtor_c8e9a(p0: *mut thread);
    #[link_name = "_ZNSt4__Cr6thread4joinEv"]
    pub fn join(p0: *mut thread);
    #[link_name = "_ZNSt4__Cr8ios_base16__call_callbacksENS0_5eventE"]
    pub fn __call_callbacks(p0: *mut ios_base, p1: ios_base_event);
    #[link_name = "_ZNSt4__Cr8ios_base7copyfmtERKS0_"]
    pub fn copyfmt(p0: *mut ios_base, p1: *const ios_base);
    #[link_name = "_ZNSt4__Cr20__get_collation_nameEPKc"]
    pub fn __get_collation_name(p0: *mut basic_string<i8>, p1: *const i8);
    #[link_name = "_ZNSt4__Cr15__get_classnameEPKcb"]
    pub fn __get_classname(p0: *const i8, p1: bool) -> u16;
    #[link_name = "_ZNKSt4__Cr23__match_any_but_newlineIcE6__execERNS_7__stateIcEE"]
    pub fn __exec(p0: *const __match_any_but_newline_i8, p1: *mut __state_i8);
    pub fn temporal_rs_AnyCalendarKind_get_for_str(p0: DiplomatStringView) -> usize;
    pub fn temporal_rs_AnyCalendarKind_parse_temporal_calendar_string(p0: DiplomatStringView) -> usize;
    pub fn temporal_rs_Calendar_identifier(p0: *const crate::opaque::Calendar) -> DiplomatStringView;
    pub fn temporal_rs_Calendar_kind(p0: *const crate::opaque::Calendar) -> capi_AnyCalendarKind;
    pub fn temporal_rs_Duration_create(
        p0: isize,
        p1: isize,
        p2: isize,
        p3: isize,
        p4: isize,
        p5: isize,
        p6: isize,
        p7: isize,
        p8: f64,
        p9: f64,
    ) -> temporal_rs_Duration_create_result;
    pub fn temporal_rs_Duration_from_partial_duration(
        p0: capi_PartialDuration,
    ) -> temporal_rs_Duration_from_partial_duration_result;
    pub fn temporal_rs_Duration_from_utf8(p0: DiplomatStringView) -> temporal_rs_Duration_from_utf8_result;
    pub fn temporal_rs_Duration_from_utf16(p0: DiplomatString16View) -> temporal_rs_Duration_from_utf16_result;
    pub fn temporal_rs_Duration_years(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_months(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_weeks(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_days(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_hours(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_minutes(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_seconds(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_milliseconds(p0: *const Duration) -> isize;
    pub fn temporal_rs_Duration_microseconds(p0: *const Duration) -> f64;
    pub fn temporal_rs_Duration_nanoseconds(p0: *const Duration) -> f64;
    pub fn temporal_rs_Duration_sign(p0: *const Duration) -> capi_Sign;
    pub fn temporal_rs_Duration_abs(p0: *const Duration) -> *mut Duration;
    pub fn temporal_rs_Duration_negated(p0: *const Duration) -> *mut Duration;
    pub fn temporal_rs_Duration_add(p0: *const Duration, p1: *const Duration) -> temporal_rs_Duration_add_result;
    pub fn temporal_rs_Duration_subtract(
        p0: *const Duration,
        p1: *const Duration,
    ) -> temporal_rs_Duration_subtract_result;
    pub fn temporal_rs_Duration_to_string(
        p0: *const Duration,
        p1: capi_ToStringRoundingOptions,
        p2: *mut DiplomatWrite,
    ) -> temporal_rs_Duration_to_string_result;
    pub fn temporal_rs_Duration_round_with_provider(
        p0: *const Duration,
        p1: capi_RoundingOptions,
        p2: capi_RelativeTo,
        p3: *const Provider,
    ) -> temporal_rs_Duration_round_with_provider_result;
    pub fn temporal_rs_Duration_compare_with_provider(
        p0: *const Duration,
        p1: *const Duration,
        p2: capi_RelativeTo,
        p3: *const Provider,
    ) -> temporal_rs_Duration_compare_with_provider_result;
    pub fn temporal_rs_Duration_total_with_provider(
        p0: *const Duration,
        p1: capi_Unit,
        p2: capi_RelativeTo,
        p3: *const Provider,
    ) -> temporal_rs_Duration_total_with_provider_result;
    pub fn temporal_rs_Duration_clone(p0: *const Duration) -> *mut Duration;
    pub fn temporal_rs_Duration_destroy(p0: *mut Duration);
    pub fn temporal_rs_I128Nanoseconds_is_valid(p0: capi_I128Nanoseconds) -> bool;
    pub fn temporal_rs_Instant_try_new(p0: capi_I128Nanoseconds) -> temporal_rs_Instant_try_new_result;
    pub fn temporal_rs_Instant_from_epoch_milliseconds(p0: isize)
    -> temporal_rs_Instant_from_epoch_milliseconds_result;
    pub fn temporal_rs_Instant_from_utf8(p0: DiplomatStringView) -> temporal_rs_Instant_from_utf8_result;
    pub fn temporal_rs_Instant_from_utf16(p0: DiplomatString16View) -> temporal_rs_Instant_from_utf16_result;
    pub fn temporal_rs_Instant_add(p0: *const Instant, p1: *const Duration) -> temporal_rs_Instant_add_result;
    pub fn temporal_rs_Instant_subtract(p0: *const Instant, p1: *const Duration)
    -> temporal_rs_Instant_subtract_result;
    pub fn temporal_rs_Instant_since(
        p0: *const Instant,
        p1: *const Instant,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_Instant_since_result;
    pub fn temporal_rs_Instant_until(
        p0: *const Instant,
        p1: *const Instant,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_Instant_until_result;
    pub fn temporal_rs_Instant_round(p0: *const Instant, p1: capi_RoundingOptions) -> temporal_rs_Instant_round_result;
    pub fn temporal_rs_Instant_compare(p0: *const Instant, p1: *const Instant) -> i8;
    pub fn temporal_rs_Instant_epoch_milliseconds(p0: *const Instant) -> isize;
    pub fn temporal_rs_Instant_epoch_nanoseconds(p0: *const Instant) -> capi_I128Nanoseconds;
    pub fn temporal_rs_Instant_to_ixdtf_string_with_provider(
        p0: *const Instant,
        p1: TimeZone_option,
        p2: capi_ToStringRoundingOptions,
        p3: *const Provider,
        p4: *mut DiplomatWrite,
    ) -> temporal_rs_Instant_to_ixdtf_string_with_provider_result;
    pub fn temporal_rs_Instant_to_zoned_date_time_iso_with_provider(
        p0: *const Instant,
        p1: capi_TimeZone,
        p2: *const Provider,
    ) -> temporal_rs_Instant_to_zoned_date_time_iso_with_provider_result;
    pub fn temporal_rs_Instant_clone(p0: *const Instant) -> *mut Instant;
    pub fn temporal_rs_Instant_destroy(p0: *mut Instant);
    pub fn temporal_rs_OwnedRelativeTo_from_utf8_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> temporal_rs_OwnedRelativeTo_from_utf8_with_provider_result;
    pub fn temporal_rs_OwnedRelativeTo_from_utf16_with_provider(
        p0: DiplomatString16View,
        p1: *const Provider,
    ) -> temporal_rs_OwnedRelativeTo_from_utf16_with_provider_result;
    pub fn temporal_rs_ParsedDate_from_utf8(p0: DiplomatStringView) -> temporal_rs_ParsedDate_from_utf8_result;
    pub fn temporal_rs_ParsedDate_from_utf16(p0: DiplomatString16View) -> temporal_rs_ParsedDate_from_utf16_result;
    pub fn temporal_rs_ParsedDate_year_month_from_utf8(
        p0: DiplomatStringView,
    ) -> temporal_rs_ParsedDate_year_month_from_utf8_result;
    pub fn temporal_rs_ParsedDate_year_month_from_utf16(
        p0: DiplomatString16View,
    ) -> temporal_rs_ParsedDate_year_month_from_utf16_result;
    pub fn temporal_rs_ParsedDate_month_day_from_utf8(
        p0: DiplomatStringView,
    ) -> temporal_rs_ParsedDate_month_day_from_utf8_result;
    pub fn temporal_rs_ParsedDate_month_day_from_utf16(
        p0: DiplomatString16View,
    ) -> temporal_rs_ParsedDate_month_day_from_utf16_result;
    pub fn temporal_rs_ParsedDate_destroy(p0: *mut ParsedDate);
    pub fn temporal_rs_ParsedDateTime_from_utf8(p0: DiplomatStringView) -> temporal_rs_ParsedDateTime_from_utf8_result;
    pub fn temporal_rs_ParsedDateTime_from_utf16(
        p0: DiplomatString16View,
    ) -> temporal_rs_ParsedDateTime_from_utf16_result;
    pub fn temporal_rs_ParsedDateTime_destroy(p0: *mut ParsedDateTime);
    pub fn temporal_rs_ParsedZonedDateTime_from_utf8_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> temporal_rs_ParsedZonedDateTime_from_utf8_with_provider_result;
    pub fn temporal_rs_ParsedZonedDateTime_from_utf16_with_provider(
        p0: DiplomatString16View,
        p1: *const Provider,
    ) -> temporal_rs_ParsedZonedDateTime_from_utf16_with_provider_result;
    pub fn temporal_rs_ParsedZonedDateTime_destroy(p0: *mut ParsedZonedDateTime);
    pub fn temporal_rs_PlainDate_try_new(
        p0: i32,
        p1: u8,
        p2: u8,
        p3: capi_AnyCalendarKind,
    ) -> temporal_rs_PlainDate_try_new_result;
    pub fn temporal_rs_PlainDate_from_partial(
        p0: capi_PartialDate,
        p1: usize,
    ) -> temporal_rs_PlainDate_from_partial_result;
    pub fn temporal_rs_PlainDate_from_parsed(p0: *const ParsedDate) -> temporal_rs_PlainDate_from_parsed_result;
    pub fn temporal_rs_PlainDate_with(
        p0: *const PlainDate,
        p1: capi_PartialDate,
        p2: usize,
    ) -> temporal_rs_PlainDate_with_result;
    pub fn temporal_rs_PlainDate_with_calendar(p0: *const PlainDate, p1: capi_AnyCalendarKind) -> *mut PlainDate;
    pub fn temporal_rs_PlainDate_calendar(p0: *const PlainDate) -> *const crate::opaque::Calendar;
    pub fn temporal_rs_PlainDate_add(
        p0: *const PlainDate,
        p1: *const Duration,
        p2: usize,
    ) -> temporal_rs_PlainDate_add_result;
    pub fn temporal_rs_PlainDate_subtract(
        p0: *const PlainDate,
        p1: *const Duration,
        p2: usize,
    ) -> temporal_rs_PlainDate_subtract_result;
    pub fn temporal_rs_PlainDate_until(
        p0: *const PlainDate,
        p1: *const PlainDate,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainDate_until_result;
    pub fn temporal_rs_PlainDate_since(
        p0: *const PlainDate,
        p1: *const PlainDate,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainDate_since_result;
    pub fn temporal_rs_PlainDate_equals(p0: *const PlainDate, p1: *const PlainDate) -> bool;
    pub fn temporal_rs_PlainDate_compare(p0: *const PlainDate, p1: *const PlainDate) -> i8;
    pub fn temporal_rs_PlainDate_year(p0: *const PlainDate) -> i32;
    pub fn temporal_rs_PlainDate_month(p0: *const PlainDate) -> u8;
    pub fn temporal_rs_PlainDate_month_code(p0: *const PlainDate, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainDate_day(p0: *const PlainDate) -> u8;
    pub fn temporal_rs_PlainDate_day_of_week(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_day_of_year(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_week_of_year(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_year_of_week(p0: *const PlainDate) -> usize;
    pub fn temporal_rs_PlainDate_days_in_week(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_days_in_month(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_days_in_year(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_months_in_year(p0: *const PlainDate) -> u16;
    pub fn temporal_rs_PlainDate_in_leap_year(p0: *const PlainDate) -> bool;
    pub fn temporal_rs_PlainDate_era(p0: *const PlainDate, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainDate_era_year(p0: *const PlainDate) -> usize;
    pub fn temporal_rs_PlainDate_to_plain_date_time(
        p0: *const PlainDate,
        p1: *const PlainTime,
    ) -> temporal_rs_PlainDate_to_plain_date_time_result;
    pub fn temporal_rs_PlainDate_to_plain_month_day(
        p0: *const PlainDate,
    ) -> temporal_rs_PlainDate_to_plain_month_day_result;
    pub fn temporal_rs_PlainDate_to_plain_year_month(
        p0: *const PlainDate,
    ) -> temporal_rs_PlainDate_to_plain_year_month_result;
    pub fn temporal_rs_PlainDate_to_zoned_date_time_with_provider(
        p0: *const PlainDate,
        p1: capi_TimeZone,
        p2: *const PlainTime,
        p3: *const Provider,
    ) -> temporal_rs_PlainDate_to_zoned_date_time_with_provider_result;
    pub fn temporal_rs_PlainDate_epoch_ms_for_utc(
        p0: *const PlainDate,
    ) -> temporal_rs_PlainDate_epoch_ms_for_utc_result;
    pub fn temporal_rs_PlainDate_to_ixdtf_string(
        p0: *const PlainDate,
        p1: capi_DisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    pub fn temporal_rs_PlainDate_clone(p0: *const PlainDate) -> *mut PlainDate;
    pub fn temporal_rs_PlainDate_destroy(p0: *mut PlainDate);
    pub fn temporal_rs_PlainDateTime_try_new(
        p0: i32,
        p1: u8,
        p2: u8,
        p3: u8,
        p4: u8,
        p5: u8,
        p6: u16,
        p7: u16,
        p8: u16,
        p9: capi_AnyCalendarKind,
    ) -> temporal_rs_PlainDateTime_try_new_result;
    pub fn temporal_rs_PlainDateTime_from_partial(
        p0: capi_PartialDateTime,
        p1: usize,
    ) -> temporal_rs_PlainDateTime_from_partial_result;
    pub fn temporal_rs_PlainDateTime_from_parsed(
        p0: *const ParsedDateTime,
    ) -> temporal_rs_PlainDateTime_from_parsed_result;
    pub fn temporal_rs_PlainDateTime_with(
        p0: *const PlainDateTime,
        p1: capi_PartialDateTime,
        p2: usize,
    ) -> temporal_rs_PlainDateTime_with_result;
    pub fn temporal_rs_PlainDateTime_with_time(
        p0: *const PlainDateTime,
        p1: *const PlainTime,
    ) -> temporal_rs_PlainDateTime_with_time_result;
    pub fn temporal_rs_PlainDateTime_with_calendar(
        p0: *const PlainDateTime,
        p1: capi_AnyCalendarKind,
    ) -> *mut PlainDateTime;
    pub fn temporal_rs_PlainDateTime_hour(p0: *const PlainDateTime) -> u8;
    pub fn temporal_rs_PlainDateTime_minute(p0: *const PlainDateTime) -> u8;
    pub fn temporal_rs_PlainDateTime_second(p0: *const PlainDateTime) -> u8;
    pub fn temporal_rs_PlainDateTime_millisecond(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_microsecond(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_nanosecond(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_calendar(p0: *const PlainDateTime) -> *const crate::opaque::Calendar;
    pub fn temporal_rs_PlainDateTime_year(p0: *const PlainDateTime) -> i32;
    pub fn temporal_rs_PlainDateTime_month(p0: *const PlainDateTime) -> u8;
    pub fn temporal_rs_PlainDateTime_month_code(p0: *const PlainDateTime, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainDateTime_day(p0: *const PlainDateTime) -> u8;
    pub fn temporal_rs_PlainDateTime_day_of_week(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_day_of_year(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_week_of_year(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_year_of_week(p0: *const PlainDateTime) -> usize;
    pub fn temporal_rs_PlainDateTime_days_in_week(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_days_in_month(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_days_in_year(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_months_in_year(p0: *const PlainDateTime) -> u16;
    pub fn temporal_rs_PlainDateTime_in_leap_year(p0: *const PlainDateTime) -> bool;
    pub fn temporal_rs_PlainDateTime_era(p0: *const PlainDateTime, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainDateTime_era_year(p0: *const PlainDateTime) -> usize;
    pub fn temporal_rs_PlainDateTime_add(
        p0: *const PlainDateTime,
        p1: *const Duration,
        p2: usize,
    ) -> temporal_rs_PlainDateTime_add_result;
    pub fn temporal_rs_PlainDateTime_subtract(
        p0: *const PlainDateTime,
        p1: *const Duration,
        p2: usize,
    ) -> temporal_rs_PlainDateTime_subtract_result;
    pub fn temporal_rs_PlainDateTime_until(
        p0: *const PlainDateTime,
        p1: *const PlainDateTime,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainDateTime_until_result;
    pub fn temporal_rs_PlainDateTime_since(
        p0: *const PlainDateTime,
        p1: *const PlainDateTime,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainDateTime_since_result;
    pub fn temporal_rs_PlainDateTime_equals(p0: *const PlainDateTime, p1: *const PlainDateTime) -> bool;
    pub fn temporal_rs_PlainDateTime_compare(p0: *const PlainDateTime, p1: *const PlainDateTime) -> i8;
    pub fn temporal_rs_PlainDateTime_round(
        p0: *const PlainDateTime,
        p1: capi_RoundingOptions,
    ) -> temporal_rs_PlainDateTime_round_result;
    pub fn temporal_rs_PlainDateTime_to_plain_date(p0: *const PlainDateTime) -> *mut PlainDate;
    pub fn temporal_rs_PlainDateTime_to_plain_time(p0: *const PlainDateTime) -> *mut PlainTime;
    pub fn temporal_rs_PlainDateTime_to_zoned_date_time_with_provider(
        p0: *const PlainDateTime,
        p1: capi_TimeZone,
        p2: capi_Disambiguation,
        p3: *const Provider,
    ) -> temporal_rs_PlainDateTime_to_zoned_date_time_with_provider_result;
    pub fn temporal_rs_PlainDateTime_epoch_ms_for_utc(
        p0: *const PlainDateTime,
    ) -> temporal_rs_PlainDateTime_epoch_ms_for_utc_result;
    pub fn temporal_rs_PlainDateTime_to_ixdtf_string(
        p0: *const PlainDateTime,
        p1: capi_ToStringRoundingOptions,
        p2: capi_DisplayCalendar,
        p3: *mut DiplomatWrite,
    ) -> temporal_rs_PlainDateTime_to_ixdtf_string_result;
    pub fn temporal_rs_PlainDateTime_clone(p0: *const PlainDateTime) -> *mut PlainDateTime;
    pub fn temporal_rs_PlainDateTime_destroy(p0: *mut PlainDateTime);
    pub fn temporal_rs_PlainMonthDay_try_new_with_overflow(
        p0: u8,
        p1: u8,
        p2: capi_AnyCalendarKind,
        p3: capi_ArithmeticOverflow,
        p4: usize,
    ) -> temporal_rs_PlainMonthDay_try_new_with_overflow_result;
    pub fn temporal_rs_PlainMonthDay_from_partial(
        p0: capi_PartialDate,
        p1: usize,
    ) -> temporal_rs_PlainMonthDay_from_partial_result;
    pub fn temporal_rs_PlainMonthDay_from_parsed(p0: *const ParsedDate)
    -> temporal_rs_PlainMonthDay_from_parsed_result;
    pub fn temporal_rs_PlainMonthDay_with(
        p0: *const PlainMonthDay,
        p1: capi_PartialDate,
        p2: usize,
    ) -> temporal_rs_PlainMonthDay_with_result;
    pub fn temporal_rs_PlainMonthDay_equals(p0: *const PlainMonthDay, p1: *const PlainMonthDay) -> bool;
    pub fn temporal_rs_PlainMonthDay_day(p0: *const PlainMonthDay) -> u8;
    pub fn temporal_rs_PlainMonthDay_calendar(p0: *const PlainMonthDay) -> *const crate::opaque::Calendar;
    pub fn temporal_rs_PlainMonthDay_month_code(p0: *const PlainMonthDay, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainMonthDay_to_plain_date(
        p0: *const PlainMonthDay,
        p1: PartialDate_option,
    ) -> temporal_rs_PlainMonthDay_to_plain_date_result;
    pub fn temporal_rs_PlainMonthDay_epoch_ms_for_utc(
        p0: *const PlainMonthDay,
    ) -> temporal_rs_PlainMonthDay_epoch_ms_for_utc_result;
    pub fn temporal_rs_PlainMonthDay_to_ixdtf_string(
        p0: *const PlainMonthDay,
        p1: capi_DisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    pub fn temporal_rs_PlainMonthDay_clone(p0: *const PlainMonthDay) -> *mut PlainMonthDay;
    pub fn temporal_rs_PlainMonthDay_destroy(p0: *mut PlainMonthDay);
    pub fn temporal_rs_PlainTime_try_new(
        p0: u8,
        p1: u8,
        p2: u8,
        p3: u16,
        p4: u16,
        p5: u16,
    ) -> temporal_rs_PlainTime_try_new_result;
    pub fn temporal_rs_PlainTime_from_partial(
        p0: capi_PartialTime,
        p1: usize,
    ) -> temporal_rs_PlainTime_from_partial_result;
    pub fn temporal_rs_PlainTime_epoch_ms_for_utc(
        p0: *const PlainTime,
    ) -> temporal_rs_PlainTime_epoch_ms_for_utc_result;
    pub fn temporal_rs_PlainTime_with(
        p0: *const PlainTime,
        p1: capi_PartialTime,
        p2: usize,
    ) -> temporal_rs_PlainTime_with_result;
    pub fn temporal_rs_PlainTime_from_utf8(p0: DiplomatStringView) -> temporal_rs_PlainTime_from_utf8_result;
    pub fn temporal_rs_PlainTime_from_utf16(p0: DiplomatString16View) -> temporal_rs_PlainTime_from_utf16_result;
    pub fn temporal_rs_PlainTime_hour(p0: *const PlainTime) -> u8;
    pub fn temporal_rs_PlainTime_minute(p0: *const PlainTime) -> u8;
    pub fn temporal_rs_PlainTime_second(p0: *const PlainTime) -> u8;
    pub fn temporal_rs_PlainTime_millisecond(p0: *const PlainTime) -> u16;
    pub fn temporal_rs_PlainTime_microsecond(p0: *const PlainTime) -> u16;
    pub fn temporal_rs_PlainTime_nanosecond(p0: *const PlainTime) -> u16;
    pub fn temporal_rs_PlainTime_add(p0: *const PlainTime, p1: *const Duration) -> temporal_rs_PlainTime_add_result;
    pub fn temporal_rs_PlainTime_subtract(
        p0: *const PlainTime,
        p1: *const Duration,
    ) -> temporal_rs_PlainTime_subtract_result;
    pub fn temporal_rs_PlainTime_until(
        p0: *const PlainTime,
        p1: *const PlainTime,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainTime_until_result;
    pub fn temporal_rs_PlainTime_since(
        p0: *const PlainTime,
        p1: *const PlainTime,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainTime_since_result;
    pub fn temporal_rs_PlainTime_equals(p0: *const PlainTime, p1: *const PlainTime) -> bool;
    pub fn temporal_rs_PlainTime_compare(p0: *const PlainTime, p1: *const PlainTime) -> i8;
    pub fn temporal_rs_PlainTime_round(
        p0: *const PlainTime,
        p1: capi_RoundingOptions,
    ) -> temporal_rs_PlainTime_round_result;
    pub fn temporal_rs_PlainTime_to_ixdtf_string(
        p0: *const PlainTime,
        p1: capi_ToStringRoundingOptions,
        p2: *mut DiplomatWrite,
    ) -> temporal_rs_PlainTime_to_ixdtf_string_result;
    pub fn temporal_rs_PlainTime_clone(p0: *const PlainTime) -> *mut PlainTime;
    pub fn temporal_rs_PlainTime_destroy(p0: *mut PlainTime);
    pub fn temporal_rs_PlainYearMonth_try_new_with_overflow(
        p0: i32,
        p1: u8,
        p2: u16,
        p3: capi_AnyCalendarKind,
        p4: capi_ArithmeticOverflow,
    ) -> temporal_rs_PlainYearMonth_try_new_with_overflow_result;
    pub fn temporal_rs_PlainYearMonth_from_partial(
        p0: capi_PartialDate,
        p1: usize,
    ) -> temporal_rs_PlainYearMonth_from_partial_result;
    pub fn temporal_rs_PlainYearMonth_from_parsed(
        p0: *const ParsedDate,
    ) -> temporal_rs_PlainYearMonth_from_parsed_result;
    pub fn temporal_rs_PlainYearMonth_with(
        p0: *const PlainYearMonth,
        p1: capi_PartialDate,
        p2: usize,
    ) -> temporal_rs_PlainYearMonth_with_result;
    pub fn temporal_rs_PlainYearMonth_year(p0: *const PlainYearMonth) -> i32;
    pub fn temporal_rs_PlainYearMonth_month(p0: *const PlainYearMonth) -> u8;
    pub fn temporal_rs_PlainYearMonth_month_code(p0: *const PlainYearMonth, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainYearMonth_in_leap_year(p0: *const PlainYearMonth) -> bool;
    pub fn temporal_rs_PlainYearMonth_days_in_month(p0: *const PlainYearMonth) -> u16;
    pub fn temporal_rs_PlainYearMonth_days_in_year(p0: *const PlainYearMonth) -> u16;
    pub fn temporal_rs_PlainYearMonth_months_in_year(p0: *const PlainYearMonth) -> u16;
    pub fn temporal_rs_PlainYearMonth_era(p0: *const PlainYearMonth, p1: *mut DiplomatWrite);
    pub fn temporal_rs_PlainYearMonth_era_year(p0: *const PlainYearMonth) -> usize;
    pub fn temporal_rs_PlainYearMonth_calendar(p0: *const PlainYearMonth) -> *const crate::opaque::Calendar;
    pub fn temporal_rs_PlainYearMonth_add(
        p0: *const PlainYearMonth,
        p1: *const Duration,
        p2: capi_ArithmeticOverflow,
    ) -> temporal_rs_PlainYearMonth_add_result;
    pub fn temporal_rs_PlainYearMonth_subtract(
        p0: *const PlainYearMonth,
        p1: *const Duration,
        p2: capi_ArithmeticOverflow,
    ) -> temporal_rs_PlainYearMonth_subtract_result;
    pub fn temporal_rs_PlainYearMonth_until(
        p0: *const PlainYearMonth,
        p1: *const PlainYearMonth,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainYearMonth_until_result;
    pub fn temporal_rs_PlainYearMonth_since(
        p0: *const PlainYearMonth,
        p1: *const PlainYearMonth,
        p2: capi_DifferenceSettings,
    ) -> temporal_rs_PlainYearMonth_since_result;
    pub fn temporal_rs_PlainYearMonth_equals(p0: *const PlainYearMonth, p1: *const PlainYearMonth) -> bool;
    pub fn temporal_rs_PlainYearMonth_compare(p0: *const PlainYearMonth, p1: *const PlainYearMonth) -> i8;
    pub fn temporal_rs_PlainYearMonth_to_plain_date(
        p0: *const PlainYearMonth,
        p1: PartialDate_option,
    ) -> temporal_rs_PlainYearMonth_to_plain_date_result;
    pub fn temporal_rs_PlainYearMonth_epoch_ms_for_utc(
        p0: *const PlainYearMonth,
    ) -> temporal_rs_PlainYearMonth_epoch_ms_for_utc_result;
    pub fn temporal_rs_PlainYearMonth_to_ixdtf_string(
        p0: *const PlainYearMonth,
        p1: capi_DisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    pub fn temporal_rs_PlainYearMonth_clone(p0: *const PlainYearMonth) -> *mut PlainYearMonth;
    pub fn temporal_rs_PlainYearMonth_destroy(p0: *mut PlainYearMonth);
    pub fn temporal_rs_Provider_new_zoneinfo64(p0: DiplomatU32View) -> temporal_rs_Provider_new_zoneinfo64_result;
    pub fn temporal_rs_Provider_empty() -> *mut Provider;
    pub fn temporal_rs_Provider_destroy(p0: *mut Provider);
    pub fn temporal_rs_TimeZone_try_from_identifier_str_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> temporal_rs_TimeZone_try_from_identifier_str_with_provider_result;
    pub fn temporal_rs_TimeZone_try_from_offset_str(
        p0: DiplomatStringView,
    ) -> temporal_rs_TimeZone_try_from_offset_str_result;
    pub fn temporal_rs_TimeZone_try_from_str_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> temporal_rs_TimeZone_try_from_str_with_provider_result;
    pub fn temporal_rs_TimeZone_identifier_with_provider(
        p0: capi_TimeZone,
        p1: *const Provider,
        p2: *mut DiplomatWrite,
    ) -> temporal_rs_TimeZone_identifier_with_provider_result;
    pub fn temporal_rs_TimeZone_utc_with_provider(p0: *const Provider)
    -> temporal_rs_TimeZone_utc_with_provider_result;
    pub fn temporal_rs_TimeZone_zero() -> capi_TimeZone;
    pub fn temporal_rs_ZonedDateTime_try_new_with_provider(
        p0: capi_I128Nanoseconds,
        p1: capi_AnyCalendarKind,
        p2: capi_TimeZone,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_try_new_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_from_partial_with_provider(
        p0: capi_PartialZonedDateTime,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: *const Provider,
    ) -> temporal_rs_ZonedDateTime_from_partial_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_from_parsed_with_provider(
        p0: *const ParsedZonedDateTime,
        p1: capi_Disambiguation,
        p2: capi_OffsetDisambiguation,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_from_parsed_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_epoch_milliseconds(p0: *const ZonedDateTime) -> isize;
    pub fn temporal_rs_ZonedDateTime_epoch_nanoseconds(p0: *const ZonedDateTime) -> capi_I128Nanoseconds;
    pub fn temporal_rs_ZonedDateTime_offset_nanoseconds(p0: *const ZonedDateTime) -> isize;
    pub fn temporal_rs_ZonedDateTime_to_instant(p0: *const ZonedDateTime) -> *mut Instant;
    pub fn temporal_rs_ZonedDateTime_with_with_provider(
        p0: *const ZonedDateTime,
        p1: capi_PartialZonedDateTime,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const Provider,
    ) -> temporal_rs_ZonedDateTime_with_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_with_timezone_with_provider(
        p0: *const ZonedDateTime,
        p1: capi_TimeZone,
        p2: *const Provider,
    ) -> temporal_rs_ZonedDateTime_with_timezone_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_timezone(p0: *const ZonedDateTime) -> capi_TimeZone;
    pub fn temporal_rs_ZonedDateTime_compare_instant(p0: *const ZonedDateTime, p1: *const ZonedDateTime) -> i8;
    pub fn temporal_rs_ZonedDateTime_equals_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: *const Provider,
    ) -> temporal_rs_ZonedDateTime_equals_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_offset(
        p0: *const ZonedDateTime,
        p1: *mut DiplomatWrite,
    ) -> temporal_rs_ZonedDateTime_offset_result;
    pub fn temporal_rs_ZonedDateTime_start_of_day_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Provider,
    ) -> temporal_rs_ZonedDateTime_start_of_day_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider(
        p0: *const ZonedDateTime,
        p1: capi_TransitionDirection,
        p2: *const Provider,
    ) -> temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_hours_in_day_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Provider,
    ) -> temporal_rs_ZonedDateTime_hours_in_day_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_to_plain_datetime(p0: *const ZonedDateTime) -> *mut PlainDateTime;
    pub fn temporal_rs_ZonedDateTime_to_plain_date(p0: *const ZonedDateTime) -> *mut PlainDate;
    pub fn temporal_rs_ZonedDateTime_to_plain_time(p0: *const ZonedDateTime) -> *mut PlainTime;
    pub fn temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider(
        p0: *const ZonedDateTime,
        p1: capi_DisplayOffset,
        p2: capi_DisplayTimeZone,
        p3: capi_DisplayCalendar,
        p4: capi_ToStringRoundingOptions,
        p5: *const Provider,
        p6: *mut DiplomatWrite,
    ) -> temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_with_calendar(
        p0: *const ZonedDateTime,
        p1: capi_AnyCalendarKind,
    ) -> *mut ZonedDateTime;
    pub fn temporal_rs_ZonedDateTime_with_plain_time_and_provider(
        p0: *const ZonedDateTime,
        p1: *const PlainTime,
        p2: *const Provider,
    ) -> temporal_rs_ZonedDateTime_with_plain_time_and_provider_result;
    pub fn temporal_rs_ZonedDateTime_add_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Duration,
        p2: usize,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_add_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_subtract_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Duration,
        p2: usize,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_subtract_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_until_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: capi_DifferenceSettings,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_until_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_since_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: capi_DifferenceSettings,
        p3: *const Provider,
    ) -> temporal_rs_ZonedDateTime_since_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_round_with_provider(
        p0: *const ZonedDateTime,
        p1: capi_RoundingOptions,
        p2: *const Provider,
    ) -> temporal_rs_ZonedDateTime_round_with_provider_result;
    pub fn temporal_rs_ZonedDateTime_hour(p0: *const ZonedDateTime) -> u8;
    pub fn temporal_rs_ZonedDateTime_minute(p0: *const ZonedDateTime) -> u8;
    pub fn temporal_rs_ZonedDateTime_second(p0: *const ZonedDateTime) -> u8;
    pub fn temporal_rs_ZonedDateTime_millisecond(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_microsecond(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_nanosecond(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_calendar(p0: *const ZonedDateTime) -> *const crate::opaque::Calendar;
    pub fn temporal_rs_ZonedDateTime_year(p0: *const ZonedDateTime) -> i32;
    pub fn temporal_rs_ZonedDateTime_month(p0: *const ZonedDateTime) -> u8;
    pub fn temporal_rs_ZonedDateTime_month_code(p0: *const ZonedDateTime, p1: *mut DiplomatWrite);
    pub fn temporal_rs_ZonedDateTime_day(p0: *const ZonedDateTime) -> u8;
    pub fn temporal_rs_ZonedDateTime_day_of_week(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_day_of_year(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_week_of_year(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_year_of_week(p0: *const ZonedDateTime) -> usize;
    pub fn temporal_rs_ZonedDateTime_days_in_week(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_days_in_month(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_days_in_year(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_months_in_year(p0: *const ZonedDateTime) -> u16;
    pub fn temporal_rs_ZonedDateTime_in_leap_year(p0: *const ZonedDateTime) -> bool;
    pub fn temporal_rs_ZonedDateTime_era(p0: *const ZonedDateTime, p1: *mut DiplomatWrite);
    pub fn temporal_rs_ZonedDateTime_era_year(p0: *const ZonedDateTime) -> usize;
    pub fn temporal_rs_ZonedDateTime_clone(p0: *const ZonedDateTime) -> *mut ZonedDateTime;
    pub fn temporal_rs_ZonedDateTime_destroy(p0: *mut ZonedDateTime);
    #[link_name = "_ZN7simdutf13validate_utf8EPKcm"]
    pub fn validate_utf8(p0: *const i8, p1: usize) -> bool;
    #[link_name = "_ZN7simdutf14validate_asciiEPKcm"]
    pub fn validate_ascii(p0: *const i8, p1: usize) -> bool;
    #[link_name = "_ZN7simdutf14validate_utf16EPKDsm"]
    pub fn validate_utf16(p0: *const u16, p1: usize) -> bool;
    #[link_name = "_ZN7simdutf20to_well_formed_utf16EPKDsmPDs"]
    pub fn to_well_formed_utf16(p0: *const u16, p1: usize, p2: *mut u16);
    #[link_name = "_ZN7simdutf23utf8_length_from_latin1EPKcm"]
    pub fn utf8_length_from_latin1(p0: *const i8, p1: usize) -> usize;
    #[link_name = "_ZN7simdutf22utf8_length_from_utf16EPKDsm"]
    pub fn utf8_length_from_utf16(p0: *const u16, p1: usize) -> usize;
    #[link_name = "_ZN7simdutf33maximal_binary_length_from_base64EPKcm"]
    pub fn maximal_binary_length_from_base64(p0: *const i8, p1: usize) -> usize;
    #[link_name = "_ZN7simdutf33maximal_binary_length_from_base64EPKDsm"]
    pub fn maximal_binary_length_from_base64_u16_ptr(p0: *const u16, p1: usize) -> usize;
    #[link_name = "_ZN7simdutf23atomic_binary_to_base64EPKcmPcNS_14base64_optionsE"]
    pub fn atomic_binary_to_base64(p0: *const i8, p1: usize, p2: *mut i8, p3: base64_options) -> usize;
    #[link_name = "_ZN7simdutf21base64_to_binary_safeEPKcmPcRmNS_14base64_optionsENS_27last_chunk_handling_optionsEb"]
    pub fn base64_to_binary_safe(
        p0: *const i8,
        p1: usize,
        p2: *mut i8,
        p3: *mut usize,
        p4: base64_options,
        p5: last_chunk_handling_options,
        p6: bool,
    ) -> result;
    #[link_name = "_ZN7simdutf21base64_to_binary_safeEPKDsmPcRmNS_14base64_optionsENS_27last_chunk_handling_optionsEb"]
    pub fn base64_to_binary_safe_u16_ptr(
        p0: *const u16,
        p1: usize,
        p2: *mut i8,
        p3: *mut usize,
        p4: base64_options,
        p5: last_chunk_handling_options,
        p6: bool,
    ) -> result;
    #[link_name = "_ZN7simdutf28atomic_base64_to_binary_safeEPKcmPcRmNS_14base64_optionsENS_27last_chunk_handling_optionsEb"]
    pub fn atomic_base64_to_binary_safe(
        p0: *const i8,
        p1: usize,
        p2: *mut i8,
        p3: *mut usize,
        p4: base64_options,
        p5: last_chunk_handling_options,
        p6: bool,
    ) -> result;
    #[link_name = "_ZN7simdutf28atomic_base64_to_binary_safeEPKDsmPcRmNS_14base64_optionsENS_27last_chunk_handling_optionsEb"]
    pub fn atomic_base64_to_binary_safe_u16_ptr(
        p0: *const u16,
        p1: usize,
        p2: *mut i8,
        p3: *mut usize,
        p4: base64_options,
        p5: last_chunk_handling_options,
        p6: bool,
    ) -> result;
    pub fn Cr_z_adler32(p0: usize, p1: *const u8, p2: u32) -> usize;
}

#[cfg(feature = "unittests")]
unsafe extern "C" {
    #[link_name = "fcntl"]
    pub fn fcntl_cfb6d(p0: i32, p1: i32) -> i32;
    #[link_name = "glob64"]
    pub fn glob(
        p0: *const i8,
        p1: i32,
        p2: Option<unsafe extern "C" fn(*const i8, i32) -> i32>,
        p3: *mut glob_t,
    ) -> i32;
    #[link_name = "globfree64"]
    pub fn globfree(p0: *mut glob_t);
    pub fn siglongjmp(p0: *mut __jmp_buf_tag, p1: i32) -> !;
    pub fn posix_spawnp(
        p0: *mut i32,
        p1: *const i8,
        p2: *const posix_spawn_file_actions_t,
        p3: *const posix_spawnattr_t,
        p4: *const *mut i8,
        p5: *const *mut i8,
    ) -> i32;
    pub fn posix_spawn_file_actions_addclose(p0: *mut posix_spawn_file_actions_t, p1: i32) -> i32;
    pub fn aligned_alloc(p0: usize, p1: usize) -> *mut rt::c_void;
    pub fn abs(p0: i32) -> i32;
    pub fn strndup(p0: *const i8, p1: usize) -> *mut i8;
    pub fn getpgrp() -> i32;
    pub fn log1p(p0: f64) -> f64;
    pub fn sqrt(p0: f64) -> f64;
    pub fn ceil(p0: f64) -> f64;
    pub fn ceilf(p0: f32) -> f32;
    pub fn floor(p0: f64) -> f64;
    pub fn floorf(p0: f32) -> f32;
    pub fn nanf(p0: *const i8) -> f32;
    pub fn nexttoward(p0: f64, p1: rt::InMemory<[u64; 3]>) -> f64;
    pub fn nearbyint(p0: f64) -> f64;
    pub fn nearbyintf(p0: f32) -> f32;
    pub fn trunc(p0: f64) -> f64;
    pub fn truncf(p0: f32) -> f32;
    pub fn utimes(p0: *const i8, p1: *const timeval) -> i32;
    pub fn asm_mov_05cd3ef5();
    pub fn asm_mov_12975e80();
    pub fn asm_mov_2d9b15e6();
    pub fn asm_mov_5f955880();
    pub fn asm_mov_d9bd898f();
    pub fn asm_mov_mov_mov_09ad0832(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: *mut rt::c_void);
    pub fn asm_mov_mov_mov_35af0126(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: *mut rt::c_void);
    pub fn asm_mov_mov_mov_4f470f1a(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: *mut rt::c_void);
    pub fn asm_mov_mov_mov_70ffdb17(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: *mut rt::c_void);
    pub fn asm_mov_mov_mov_ea938657(p0: *mut rt::c_void, p1: *mut rt::c_void, p2: *mut rt::c_void, p3: *mut rt::c_void);
    #[link_name = "_ZN4absl9SymbolizeEPKvPci"]
    pub fn Symbolize(p0: *const rt::c_void, p1: *mut i8, p2: i32) -> bool;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl11ReadOneWordEv"]
    pub fn ReadOneWord(p0: *const FlagImpl) -> isize;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl11ReadOneBoolEv"]
    pub fn ReadOneBool(p0: *const FlagImpl) -> bool;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl4ReadEPv"]
    pub fn Read(p0: *const FlagImpl, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl14flags_internal8FlagImpl11SetCallbackEPFvvE"]
    pub fn SetCallback(p0: *mut FlagImpl, p1: Option<unsafe extern "C" fn()>);
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl4NameEv"]
    pub fn Name(p0: *const FlagImpl) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZN4absl14flags_internal23RegisterCommandLineFlagERNS_15CommandLineFlagEPKc"]
    pub fn RegisterCommandLineFlag(p0: *mut CommandLineFlag, p1: *const i8) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPbPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEE"]
    pub fn AbslParseFlag(p0: basic_string_view<i8, char_traits_i8>, p1: *mut bool, p2: *mut basic_string<i8>) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPmPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEE"]
    pub fn AbslParseFlag_usize_ptr(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: *mut usize,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEESA_"]
    pub fn AbslParseFlag_string_ptr(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: *mut basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl14flags_internal15AbslUnparseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEE"]
    pub fn AbslUnparseFlag_string_view(p0: *mut basic_string<i8>, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl14flags_internal7UnparseEb"]
    pub fn Unparse(p0: *mut basic_string<i8>, p1: bool);
    #[link_name = "_ZN4absl14flags_internal7UnparseEm"]
    pub fn Unparse_usize(p0: *mut basic_string<i8>, p1: usize);
    #[link_name = "_ZN4absl20ParseAbseilFlagsOnlyEiPPcRNSt4__Cr6vectorIS0_NS2_9allocatorIS0_EEEERNS3_INS_16UnrecognizedFlagENS4_IS8_EEEE"]
    pub fn ParseAbseilFlagsOnly(p0: i32, p1: *mut *mut i8, p2: *mut vector_i8_ptr, p3: *mut vector_UnrecognizedFlag);
    #[link_name = "_ZN4absl16ParseCommandLineEiPPc"]
    pub fn ParseCommandLine(p0: *mut vector_i8_ptr, p1: i32, p2: *mut *mut i8);
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilderC1EPKc"]
    pub fn log_internal_ctor_i8_ptr(p0: *mut CheckOpMessageBuilder, p1: *const i8);
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilder7ForVar2Ev"]
    pub fn ForVar2(p0: *mut CheckOpMessageBuilder) -> *mut ostream;
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilder9NewStringEv"]
    pub fn NewString(p0: *mut CheckOpMessageBuilder) -> *const i8;
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS_11LogSeverityE"]
    pub fn ctor_i8_ptr_i32_LogSeverity(p0: *mut LogMessage, p1: *const i8, p2: i32, p3: LogSeverity);
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS1_10WarningTagE"]
    pub fn ctor_i8_ptr_i32_WarningTag(p0: *mut LogMessage, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS1_8ErrorTagE"]
    pub fn ctor_i8_ptr_i32_ErrorTag(p0: *mut LogMessage, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal10LogMessageD1Ev"]
    pub fn log_internal_dtor_bae53(p0: *mut LogMessage);
    #[link_name = "_ZN4absl12log_internal10LogMessage10WithPerrorEv"]
    pub fn WithPerror(p0: *mut LogMessage) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessagelsERKNSt4__Cr12basic_stringIcNS2_11char_traitsIcEENS2_9allocatorIcEEEE"]
    pub fn op_shl(p0: *mut LogMessage, p1: *const basic_string<i8>) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessagelsENSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEE"]
    pub fn op_shl_string_view(p0: *mut LogMessage, p1: basic_string_view<i8, char_traits_i8>) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessage5FlushEv"]
    pub fn log_internal_Flush(p0: *mut LogMessage);
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamViewC1ERNS1_14LogMessageDataE"]
    pub fn ctor_LogMessageData_ref(p0: *mut LogMessage_OstreamView, p1: *mut LogMessage_LogMessageData);
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamViewD1Ev"]
    pub fn log_internal_dtor_10c3a(p0: *mut LogMessage_OstreamView);
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamView6streamEv"]
    pub fn stream(p0: *mut LogMessage_OstreamView) -> *mut ostream;
    #[link_name = "_ZN4absl12log_internal10LogMessage19CopyToEncodedBufferILNS1_10StringTypeE0EEEvNSt4__Cr17basic_string_viewIcNS4_11char_traitsIcEEEE"]
    pub fn CopyToEncodedBuffer_0(p0: *mut LogMessage, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl12log_internal10LogMessage19CopyToEncodedBufferILNS1_10StringTypeE1EEEvNSt4__Cr17basic_string_viewIcNS4_11char_traitsIcEEEE"]
    pub fn CopyToEncodedBuffer_1(p0: *mut LogMessage, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalC1EPKci"]
    pub fn ctor_i8_ptr_i32(p0: *mut LogMessageFatal, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalC1EPKciS3_"]
    pub fn ctor_i8_ptr_i32_i8_ptr(p0: *mut LogMessageFatal, p1: *const i8, p2: i32, p3: *const i8);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalD1Ev"]
    pub fn log_internal_dtor_fa215(p0: *mut LogMessageFatal) -> !;
    #[link_name = "_ZN4absl15random_internal24InitDiscreteDistributionEPNSt4__Cr6vectorIdNS1_9allocatorIdEEEE"]
    pub fn InitDiscreteDistribution(p0: *mut vector_pair_f64_usize, p1: *mut vector_f64);
    #[link_name = "_ZN4absl15random_internal24GetEntropyFromRandenPoolEPvm"]
    pub fn GetEntropyFromRandenPool(p0: *mut rt::c_void, p1: usize);
    #[link_name = "_ZN4absl15random_internal6RandenC1Ev"]
    pub fn random_internal_ctor(p0: *mut Randen);
    #[link_name = "_ZN4absl15random_internal11RandenHwAes8GenerateEPKvPv"]
    pub fn random_internal_Generate_void_ptr_void_ptr_2ac70(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal11RandenHwAes6AbsorbEPKvPv"]
    pub fn random_internal_Absorb_void_ptr_void_ptr_c0ca6(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal10RandenSlow8GenerateEPKvPv"]
    pub fn random_internal_Generate_void_ptr_void_ptr_a067a(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal10RandenSlow6AbsorbEPKvPv"]
    pub fn random_internal_Absorb_void_ptr_void_ptr_849bb(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl9CUnescapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEES9_"]
    pub fn CUnescape(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: *mut basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl7CEscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn CEscape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl19WebSafeBase64EscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn WebSafeBase64Escape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl21WebSafeBase64UnescapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEE"]
    pub fn WebSafeBase64Unescape(p0: basic_string_view<i8, char_traits_i8>, p1: *mut basic_string<i8>) -> bool;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS0_7VoidPtrENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_VoidPtr(p0: usize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_string_view(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal14ConvertBoolArgEbPNS0_14FormatSinkImplE"]
    pub fn ConvertBoolArg(p0: bool, p1: *mut FormatSinkImpl) -> bool;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEcNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_8c59d(
        p0: i8,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEaNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn str_format_internal_FormatConvertImpl_i8_FormatConversionSpecImpl_FormatSinkImpl_ptr_cec91(
        p0: i8,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEsNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_i16(p0: i16, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplElNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_isize(p0: isize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS_6int128ENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_int128(p0: int128, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS_7uint128ENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn FormatConvertImpl_uint128(
        p0: rt::Words<u64, u64>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal13FormatUntypedENS0_17FormatRawSinkImplENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn FormatUntyped(p0: FormatRawSinkImpl, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>) -> bool;
    #[link_name = "_ZN4absl19str_format_internal10AppendPackEPNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn AppendPack(
        p0: *mut basic_string<i8>,
        p1: UntypedFormatSpecImpl,
        p2: Span<FormatArgImpl>,
    ) -> *mut basic_string<i8>;
    #[link_name = "_ZN4absl19str_format_internal10FormatPackENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn FormatPack(p0: *mut basic_string<i8>, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>);
    #[link_name = "_ZN4absl19str_format_internal7FprintFEP8_IO_FILENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn FprintF(p0: *mut _IO_FILE, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>) -> i32;
    #[link_name = "_ZN4absl16strings_internal13StringifySink6AppendENSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEE"]
    pub fn Append(p0: *mut StringifySink, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl10SimpleAtodENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPd"]
    pub fn SimpleAtod(p0: basic_string_view<i8, char_traits_i8>, p1: *mut f64) -> bool;
    #[link_name = "_ZN4absl16numbers_internal16safe_strto8_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPai"]
    pub fn safe_strto8_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut i8, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto16_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPsi"]
    pub fn safe_strto16_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut i16, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto32_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPii"]
    pub fn safe_strto32_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut i32, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto64_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPli"]
    pub fn safe_strto64_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut isize, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strtou8_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPhi"]
    pub fn safe_strtou8_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut u8, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou16_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPti"]
    pub fn safe_strtou16_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut u16, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou32_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPji"]
    pub fn safe_strtou32_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut u32, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou64_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPmi"]
    pub fn safe_strtou64_base(p0: basic_string_view<i8, char_traits_i8>, p1: *mut usize, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEiPc"]
    pub fn FastIntToBuffer(p0: i32, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferElPc"]
    pub fn FastIntToBuffer_isize(p0: isize, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEmPc"]
    pub fn FastIntToBuffer_usize(p0: usize, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16strings_internal9CatPiecesESt16initializer_listINSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEEE"]
    pub fn CatPieces(p0: *mut basic_string<i8>, p1: initializer_list_string_view);
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumE"]
    pub fn StrAppend(p0: *mut basic_string<i8>, p1: *const AlphaNum);
    #[link_name = "_ZN4absl13StrReplaceAllENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEESt16initializer_listINS0_4pairIS4_S4_EEE"]
    pub fn StrReplaceAll(
        p0: *mut basic_string<i8>,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: initializer_list<pair_string_view_string_view>,
    );
    #[link_name = "_ZNK4absl6ByChar4FindENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEm"]
    pub fn Find(
        p0: *const ByChar,
        p1: basic_string_view<i8, char_traits_i8>,
        p2: usize,
    ) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZN4absl5Mutex11lock_sharedEv"]
    pub fn lock_shared(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex13unlock_sharedEv"]
    pub fn unlock_shared(p0: *mut Mutex);
    pub fn AbslInternalSleepFor(p0: crate::lib::third_party::abseil_cpp::absl::time::time::Duration);
    #[link_name = "_ZN4absl8DurationpLES0_"]
    pub fn op_add_assign(
        p0: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p1: crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
    ) -> *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmIES0_"]
    pub fn op_sub_assign(
        p0: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p1: crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
    ) -> *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmLEl"]
    pub fn op_mul_assign_isize(
        p0: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p1: isize,
    ) -> *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmLEd"]
    pub fn op_mul_assign(
        p0: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p1: f64,
    ) -> *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationdVEl"]
    pub fn op_div_assign(
        p0: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p1: isize,
    ) -> *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
    #[link_name = "_ZN4absl15ToDoubleSecondsENS_8DurationE"]
    pub fn ToDoubleSeconds(p0: crate::lib::third_party::abseil_cpp::absl::time::time::Duration) -> f64;
    #[link_name = "_ZN4absl14FormatDurationENS_8DurationE"]
    pub fn FormatDuration(
        p0: *mut basic_string<i8>,
        p1: crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
    );
    #[link_name = "_ZN4absl13ParseDurationENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS_8DurationE"]
    pub fn ParseDuration(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
    ) -> bool;
    #[link_name = "_ZN4absl13AbslParseFlagENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS_8DurationEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEE"]
    pub fn AbslParseFlag_Duration_ptr(
        p0: basic_string_view<i8, char_traits_i8>,
        p1: *mut crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl15AbslUnparseFlagENS_8DurationE"]
    pub fn AbslUnparseFlag(
        p0: *mut basic_string<i8>,
        p1: crate::lib::third_party::abseil_cpp::absl::time::time::Duration,
    );
    #[link_name = "_ZN6icu_786Locale10getDefaultEv"]
    pub fn getDefault() -> *const Locale;
    #[link_name = "_ZNK6icu_7810UnicodeSeteqERKS0_"]
    pub fn op_eq_UnicodeSet_ref(p0: *const UnicodeSet, p1: *const UnicodeSet) -> bool;
    #[link_name = "_ZN4Json17CharReaderBuilderC1Ev"]
    pub fn Json_ctor_e4e80(p0: *mut CharReaderBuilder);
    #[link_name = "_ZN4Json17CharReaderBuilderD1Ev"]
    pub fn Json_dtor_17501(p0: *mut CharReaderBuilder);
    #[link_name = "_ZNK4Json17CharReaderBuilder13newCharReaderEv"]
    pub fn newCharReader(p0: *const CharReaderBuilder) -> *mut CharReader;
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"]
    pub fn ctor_ValueType(p0: *mut Value, p1: ValueType);
    #[link_name = "_ZN4Json5ValueC1Ed"]
    pub fn Json_ctor_f64(p0: *mut Value, p1: f64);
    #[link_name = "_ZN4Json5ValueC1ERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEE"]
    pub fn Json_ctor_string_ref(p0: *mut Value, p1: *const basic_string<i8>);
    #[link_name = "_ZN4Json5ValueC1Eb"]
    pub fn ctor_bool(p0: *mut Value, p1: bool);
    #[link_name = "_ZN4Json5ValueC1ERKS0_"]
    pub fn Json_ctor_Value_ref_e9d08(p0: *mut Value, p1: *const Value);
    #[link_name = "_ZN4Json5ValueC1EOS0_"]
    pub fn Json_ctor_Value_ref_6eaf1(p0: *mut Value, p1: *mut Value);
    #[link_name = "_ZN4Json5ValueD1Ev"]
    pub fn Json_dtor_2e845(p0: *mut Value);
    #[link_name = "_ZN4Json5ValueaSERKS0_"]
    pub fn Json_op_assign_Value_ref_03fea(p0: *mut Value, p1: *const Value) -> *mut Value;
    #[link_name = "_ZN4Json5ValueaSEOS0_"]
    pub fn Json_op_assign_Value_ref_527df(p0: *mut Value, p1: *mut Value) -> *mut Value;
    #[link_name = "_ZNK4Json5Value4sizeEv"]
    pub fn Json_size_const(p0: *const Value) -> u32;
    #[link_name = "_ZN4Json5Value6appendERKS0_"]
    pub fn append_Value_ref(p0: *mut Value, p1: *const Value) -> *mut Value;
    #[link_name = "_ZN4Json5ValueixEPKc"]
    pub fn op_index(p0: *mut Value, p1: *const i8) -> *mut Value;
    #[link_name = "_ZN4Json5ValueixERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEE"]
    pub fn op_index_string_ref(p0: *mut Value, p1: *const basic_string<i8>) -> *mut Value;
    #[link_name = "_ZN4Json11writeStringERKNS_12StreamWriter7FactoryERKNS_5ValueE"]
    pub fn writeString(p0: *mut basic_string<i8>, p1: *const StreamWriter_Factory, p2: *const Value);
    #[link_name = "_ZN4Json19StreamWriterBuilderC1Ev"]
    pub fn Json_ctor_ec907(p0: *mut StreamWriterBuilder);
    #[link_name = "_ZN4Json19StreamWriterBuilderD1Ev"]
    pub fn Json_dtor_3d640(p0: *mut StreamWriterBuilder);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIccEEPcEEvT0_S5_T_"]
    pub fn __Cr___sort___less_i8_ref_i8_ptr_i8_ptr_i8_ptr___less_i8_ref_833_5ff87(
        p0: *mut i8,
        p1: *mut i8,
        p2: *mut __Cr___less_a4035<i8>,
    );
    #[link_name = "_ZNSt13exception_ptrC1ERKS_"]
    pub fn ctor_exception_ptr_ref(p0: *mut exception_ptr, p1: *const exception_ptr);
    #[link_name = "_ZNSt13exception_ptrD1Ev"]
    pub fn std__dtor_4e3d4(p0: *mut exception_ptr);
    #[link_name = "_ZSt17rethrow_exceptionSt13exception_ptr"]
    pub fn rethrow_exception(p0: *mut exception_ptr) -> !;
    #[link_name = "_ZNSt4__Cr10filesystem6__copyERKNS0_4pathES3_NS0_12copy_optionsEPNS_10error_codeE"]
    pub fn __copy(p0: *const path, p1: *const path, p2: copy_options, p3: *mut error_code);
    #[link_name = "_ZNSt4__Cr10filesystem20__create_directoriesERKNS0_4pathEPNS_10error_codeE"]
    pub fn __create_directories(p0: *const path, p1: *mut error_code) -> bool;
    #[link_name = "_ZNSt4__Cr10filesystem12__remove_allERKNS0_4pathEPNS_10error_codeE"]
    pub fn __remove_all(p0: *const path, p1: *mut error_code) -> usize;
    #[link_name = "_ZNSt4__Cr10filesystem8__removeERKNS0_4pathEPNS_10error_codeE"]
    pub fn __remove(p0: *const path, p1: *mut error_code) -> bool;
    #[link_name = "_ZNSt4__Cr10filesystem8__renameERKNS0_4pathES3_PNS_10error_codeE"]
    pub fn __rename(p0: *const path, p1: *const path, p2: *mut error_code);
    #[link_name = "_ZNSt4__Cr10filesystem21__temp_directory_pathEPNS_10error_codeE"]
    pub fn __temp_directory_path(p0: *mut path, p1: *mut error_code);
    #[link_name = "_ZNKSt4__Cr10filesystem4path13__parent_pathEv"]
    pub fn __parent_path(p0: *const path) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path6__stemEv"]
    pub fn __stem(p0: *const path) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZNSt4__Cr10filesystem28recursive_directory_iteratorC1ERKNS0_4pathENS0_17directory_optionsEPNS_10error_codeE"]
    pub fn ctor_path_ref_directory_options_error_code_ptr(
        p0: *mut recursive_directory_iterator,
        p1: *const path,
        p2: directory_options,
        p3: *mut error_code,
    );
    #[link_name = "_ZNKSt4__Cr10filesystem28recursive_directory_iterator13__dereferenceEv"]
    pub fn filesystem___dereference_const_ac28f(p0: *const recursive_directory_iterator) -> *const directory_entry;
    #[link_name = "_ZNSt4__Cr10filesystem28recursive_directory_iterator11__incrementEPNS_10error_codeE"]
    pub fn filesystem___increment_error_code_ptr_47d4f(
        p0: *mut recursive_directory_iterator,
        p1: *mut error_code,
    ) -> *mut recursive_directory_iterator;
    pub fn expf(p0: f32) -> f32;
    pub fn logf(p0: f32) -> f32;
    pub fn log(p0: f64) -> f64;
    pub fn log1pf(p0: f32) -> f32;
    pub fn nexttowardf(p0: f32, p1: rt::InMemory<[u64; 3]>) -> f32;
    #[link_name = "_ZNKSt4__Cr10error_code7messageEv"]
    pub fn message(p0: *mut basic_string<i8>, p1: *const error_code);
    #[link_name = "_ZNSt4__Cr6thread6detachEv"]
    pub fn detach(p0: *mut thread);
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state10__sub_waitERNS_11unique_lockINS_5mutexEEE"]
    pub fn __sub_wait(p0: *mut __assoc_sub_state, p1: *mut unique_lock_mutex);
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state4waitEv"]
    pub fn wait(p0: *mut __assoc_sub_state);
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state9__executeEv"]
    pub fn __execute(p0: *mut __assoc_sub_state);
}

#[cfg(feature = "torque_base")]
unsafe extern "C" {
    #[link_name = "_ZNSt4__Cr17bad_function_callD1Ev"]
    pub fn __Cr_dtor_577b3(p0: *mut bad_function_call);
    #[link_name = "_ZNSt19bad_optional_accessD1Ev"]
    pub fn std__dtor_ce64a(p0: *mut bad_optional_access);
}

#[cfg(feature = "tests")]
unsafe extern "C" {
    pub fn nan(p0: *const i8) -> f64;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_f"]
    pub fn to_chars(p0: *mut i8, p1: *mut i8, p2: f32) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_d"]
    pub fn to_chars_i8_ptr_i8_ptr_f64(p0: *mut i8, p1: *mut i8, p2: f64) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_e"]
    pub fn to_chars_i8_ptr_i8_ptr_rtf80(p0: *mut i8, p1: *mut i8, p2: rt::InMemory<[u64; 3]>) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_fNS_12chars_formatE"]
    pub fn to_chars_i8_ptr_i8_ptr_f32_chars_format(
        p0: *mut i8,
        p1: *mut i8,
        p2: f32,
        p3: chars_format,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_dNS_12chars_formatE"]
    pub fn to_chars_i8_ptr_i8_ptr_f64_chars_format(
        p0: *mut i8,
        p1: *mut i8,
        p2: f64,
        p3: chars_format,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_eNS_12chars_formatE"]
    pub fn to_chars_i8_ptr_i8_ptr_rtf80_chars_format(
        p0: *mut i8,
        p1: *mut i8,
        p2: rt::InMemory<[u64; 3]>,
        p3: chars_format,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_fNS_12chars_formatEi"]
    pub fn to_chars_i8_ptr_i8_ptr_f32_chars_format_i32(
        p0: *mut i8,
        p1: *mut i8,
        p2: f32,
        p3: chars_format,
        p4: i32,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_dNS_12chars_formatEi"]
    pub fn to_chars_i8_ptr_i8_ptr_f64_chars_format_i32(
        p0: *mut i8,
        p1: *mut i8,
        p2: f64,
        p3: chars_format,
        p4: i32,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_eNS_12chars_formatEi"]
    pub fn to_chars_i8_ptr_i8_ptr_rtf80_chars_format_i32(
        p0: *mut i8,
        p1: *mut i8,
        p2: rt::InMemory<[u64; 3]>,
        p3: chars_format,
        p4: i32,
    ) -> to_chars_result;
}

#[cfg(feature = "testing")]
unsafe extern "C" {
    pub fn setlocale(p0: i32, p1: *const i8) -> *mut i8;
    pub fn getaddrinfo(p0: *const i8, p1: *const i8, p2: *const addrinfo, p3: *mut *mut addrinfo) -> i32;
    pub fn freeaddrinfo(p0: *mut addrinfo);
    pub fn gai_strerror(p0: i32) -> *const i8;
    pub fn pthread_mutex_init(p0: *mut pthread_mutex_t, p1: *const pthread_mutexattr_t) -> i32;
    pub fn pthread_mutex_destroy(p0: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutex_lock(p0: *mut pthread_mutex_t) -> i32;
    pub fn pthread_mutex_unlock(p0: *mut pthread_mutex_t) -> i32;
    pub fn rand() -> i32;
    pub fn _Exit(p0: i32) -> !;
    pub fn strstr(p0: *const i8, p1: *const i8) -> *mut i8;
    pub fn strcasecmp(p0: *const i8, p1: *const i8) -> i32;
    pub fn tzset();
    pub fn dup(p0: i32) -> i32;
    pub fn execv(p0: *const i8, p1: *const *mut i8) -> i32;
    pub fn getpagesize() -> i32;
    pub fn wcscmp(p0: *const i32, p1: *const i32) -> i32;
    pub fn wcscasecmp(p0: *const i32, p1: *const i32) -> i32;
    pub fn wcsstr(p0: *const i32, p1: *const i32) -> *const i32;
    #[link_name = "wcslen"]
    pub fn wcslen_i32_ptr(p0: *const i32) -> usize;
    pub fn clone(
        p0: Option<unsafe extern "C" fn(*mut rt::c_void) -> i32>,
        p1: *mut rt::c_void,
        p2: i32,
        p3: *mut rt::c_void,
    ) -> i32;
    pub fn mincore(p0: *mut rt::c_void, p1: usize, p2: *mut u8) -> i32;
    #[link_name = "_ZN4absl19GetCurrentTimeNanosEv"]
    pub fn GetCurrentTimeNanos() -> isize;
    #[link_name = "_ZNSt4__Cr6chrono12steady_clock3nowEv"]
    pub fn chrono_now_726c2() -> usize;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock3nowEv"]
    pub fn chrono_now_0b55f() -> usize;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock11from_time_tEl"]
    pub fn from_time_t(p0: isize) -> usize;
    #[link_name = "_ZNSt4__Cr18condition_variableD1Ev"]
    pub fn __Cr_dtor_28e51(p0: *mut condition_variable);
    #[link_name = "_ZNSt4__Cr18condition_variable10notify_allEv"]
    pub fn notify_all(p0: *mut condition_variable);
    #[link_name = "_ZNSt4__Cr10filesystem18directory_iteratorC1ERKNS0_4pathEPNS_10error_codeENS0_17directory_optionsE"]
    pub fn ctor_path_ref_error_code_ptr_directory_options(
        p0: *mut directory_iterator,
        p1: *const path,
        p2: *mut error_code,
        p3: directory_options,
    );
    #[link_name = "_ZNSt4__Cr10filesystem18directory_iterator11__incrementEPNS_10error_codeE"]
    pub fn filesystem___increment_error_code_ptr_e68f8(
        p0: *mut directory_iterator,
        p1: *mut error_code,
    ) -> *mut directory_iterator;
    #[link_name = "_ZNKSt4__Cr10filesystem18directory_iterator13__dereferenceEv"]
    pub fn filesystem___dereference_const_56046(p0: *const directory_iterator) -> *const directory_entry;
    #[link_name = "_ZNSt4__Cr10filesystem8__statusERKNS0_4pathEPNS_10error_codeE"]
    pub fn __status(p0: *mut file_status, p1: *const path, p2: *mut error_code);
    #[link_name = "_ZNKSt4__Cr10filesystem4path9__compareENS_17basic_string_viewIcNS_11char_traitsIcEEEE"]
    pub fn __compare(p0: *const path, p1: basic_string_view<i8, char_traits_i8>) -> i32;
    #[link_name = "_ZNKSt4__Cr10filesystem4path16__root_directoryEv"]
    pub fn __root_directory(p0: *const path) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path10__filenameEv"]
    pub fn __filename(p0: *const path) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path11__extensionEv"]
    pub fn __extension(p0: *const path) -> basic_string_view<i8, char_traits_i8>;
    #[link_name = "_ZNSt4__Cr6localeaSERKS0_"]
    pub fn op_assign_locale_ref(p0: *mut locale, p1: *const locale) -> *const locale;
    pub fn log2(p0: f64) -> f64;
    #[link_name = "_ZNSt4__Cr16generic_categoryEv"]
    pub fn generic_category() -> *const error_category;
    #[link_name = "_ZNSt4__Cr15system_categoryEv"]
    pub fn system_category() -> *const error_category;
}

#[cfg(feature = "shell")]
unsafe extern "C" {
    pub fn unsetenv(p0: *const i8) -> i32;
    pub fn execvp(p0: *const i8, p1: *const *mut i8) -> i32;
    #[link_name = "select"]
    pub fn select_i32(p0: i32, p1: *mut fd_set, p2: *mut fd_set, p3: *mut fd_set, p4: *mut timeval) -> i32;
    pub fn send(p0: i32, p1: *const rt::c_void, p2: usize, p3: i32) -> isize;
    pub fn recv(p0: i32, p1: *mut rt::c_void, p2: usize, p3: i32) -> isize;
    pub fn umask(p0: u32) -> u32;
    pub fn waitid(p0: idtype_t, p1: u32, p2: *mut siginfo_t, p3: i32) -> i32;
    #[link_name = "_ZN15partition_alloc8internal21PartitionAddressSpace4InitEv"]
    pub fn Init();
    #[link_name = "_ZN15partition_alloc8internal21PartitionAddressSpace20InitConfigurablePoolEmmi"]
    pub fn InitConfigurablePool(p0: usize, p1: usize, p2: i32);
    #[link_name = "_ZN15partition_alloc18PartitionAllocatorC1Ev"]
    pub fn partition_alloc_ctor(p0: *mut PartitionAllocator);
    #[link_name = "_ZN15partition_alloc18PartitionAllocatorD1Ev"]
    pub fn partition_alloc_dtor(p0: *mut PartitionAllocator);
    #[link_name = "_ZN15partition_alloc18PartitionAllocator4initENS_16PartitionOptionsE"]
    pub fn init_PartitionOptions(p0: *mut PartitionAllocator, p1: *mut PartitionOptions);
    #[link_name = "_ZN15partition_alloc13PartitionRoot28EnableThreadCacheIfSupportedEv"]
    pub fn EnableThreadCacheIfSupported(p0: *mut PartitionRoot);
    #[link_name = "_ZN15partition_alloc13PartitionRoot5AllocILNS_8internal10AllocFlagsE269EEEPvmPKc"]
    pub fn Alloc_269(p0: *mut PartitionRoot, p1: usize, p2: *const i8) -> *mut rt::c_void;
    #[link_name = "_ZN15partition_alloc13PartitionRoot5AllocILNS_8internal10AllocFlagsE271EEEPvmPKc"]
    pub fn Alloc_271(p0: *mut PartitionRoot, p1: usize, p2: *const i8) -> *mut rt::c_void;
    #[link_name = "_ZN15partition_alloc13PartitionRoot10FreeInlineILNS_8internal9FreeFlagsE1ETpTkNS_8FreeHintEJEEEvPvDpT0_"]
    pub fn FreeInline_1(p0: *mut PartitionRoot, p1: *mut rt::c_void);
    #[link_name = "_ZN15partition_alloc13PartitionRoot18AdjustSlotSpanRingEsi"]
    pub fn AdjustSlotSpanRing(p0: *mut PartitionRoot, p1: i16, p2: i32);
    #[link_name = "_ZN14allocator_shim19ConfigurePartitionsEN15partition_alloc8internal4base11StrongAliasINS_12EnableBrpTagEbEEmNS3_INS_22EnableMemoryTaggingTagEbEENS0_25TagViolationReportingModeENS_18BucketDistributionENS1_29SchedulerLoopQuarantineConfigESA_SA_NS3_INS_28EventuallyZeroFreedMemoryTagEbEENS3_INS_33EnableTighterAlignedAllocBoundTagEbEE"]
    pub fn ConfigurePartitions(
        p0: u8,
        p1: usize,
        p2: u8,
        p3: TagViolationReportingMode,
        p4: BucketDistribution,
        p5: SchedulerLoopQuarantineConfig,
        p6: SchedulerLoopQuarantineConfig,
        p7: SchedulerLoopQuarantineConfig,
        p8: u8,
        p9: u8,
    );
    #[link_name = "_ZN14allocator_shim8internal20PartitionAllocMalloc9AllocatorEm"]
    pub fn Allocator(p0: usize) -> *mut PartitionRoot;
    #[link_name = "_ZN15partition_alloc11ThreadCache20SetLargestCachedSizeEm"]
    pub fn SetLargestCachedSize(p0: usize);
}

#[cfg(feature = "redline")]
unsafe extern "C" {
    pub fn sigfillset(p0: *mut __sigset_t) -> i32;
    pub fn posix_spawn(
        p0: *mut i32,
        p1: *const i8,
        p2: *const posix_spawn_file_actions_t,
        p3: *const posix_spawnattr_t,
        p4: *const *mut i8,
        p5: *const *mut i8,
    ) -> i32;
    pub fn posix_spawnattr_init(p0: *mut posix_spawnattr_t) -> i32;
    pub fn posix_spawnattr_destroy(p0: *mut posix_spawnattr_t) -> i32;
    pub fn posix_spawnattr_setsigdefault(p0: *mut posix_spawnattr_t, p1: *const __sigset_t) -> i32;
    pub fn posix_spawnattr_setsigmask(p0: *mut posix_spawnattr_t, p1: *const __sigset_t) -> i32;
    pub fn posix_spawnattr_setflags(p0: *mut posix_spawnattr_t, p1: i16) -> i32;
    pub fn posix_spawnattr_setpgroup(p0: *mut posix_spawnattr_t, p1: i32) -> i32;
    pub fn posix_spawn_file_actions_addopen(
        p0: *mut posix_spawn_file_actions_t,
        p1: i32,
        p2: *const i8,
        p3: i32,
        p4: u32,
    ) -> i32;
    #[link_name = "mkstemps64"]
    pub fn mkstemps(p0: *mut i8, p1: i32) -> i32;
    pub fn access(p0: *const i8, p1: i32) -> i32;
    #[link_name = "lseek64"]
    pub fn lseek(p0: i32, p1: isize, p2: i32) -> isize;
    #[link_name = "pwrite64"]
    pub fn pwrite(p0: i32, p1: *const rt::c_void, p2: usize, p3: isize) -> isize;
    pub fn pipe2(p0: *mut i32, p1: i32) -> i32;
    pub fn dup3(p0: i32, p1: i32, p2: i32) -> i32;
    #[link_name = "prlimit64"]
    pub fn prlimit(p0: i32, p1: __rlimit_resource, p2: *const rlimit, p3: *mut rlimit) -> i32;
    pub fn __memcpy_chk(p0: *mut rt::c_void, p1: *const rt::c_void, p2: usize, p3: usize) -> *mut rt::c_void;
    pub fn __memset_chk(p0: *mut rt::c_void, p1: i32, p2: usize, p3: usize) -> *mut rt::c_void;
    #[link_name = "readlink"]
    pub fn __readlink_alias(p0: *const i8, p1: *mut i8, p2: usize) -> isize;
    pub fn shm_open(p0: *const i8, p1: i32, p2: u32) -> i32;
    pub fn shm_unlink(p0: *const i8) -> i32;
    #[link_name = "_ZNSt4__Cr11__call_onceERVmPvPFvS2_E"]
    pub fn __call_once(p0: *mut usize, p1: *mut rt::c_void, p2: Option<unsafe extern "C" fn(*mut rt::c_void)>);
}

#[cfg(feature = "benchmarks")]
unsafe extern "C" {
    pub fn pfm_initialize() -> i32;
    pub fn pfm_get_os_event_encoding(p0: *const i8, p1: i32, p2: pfm_os_t, p3: *mut rt::c_void) -> i32;
    pub fn getloadavg(p0: *mut f64, p1: i32) -> i32;
    pub fn strncat(p0: *mut i8, p1: *const i8, p2: usize) -> *mut i8;
    pub fn gmtime_r(p0: *const isize, p1: *mut tm) -> *mut tm;
    pub fn gethostname(p0: *mut i8, p1: usize) -> i32;
    #[link_name = "syscall"]
    pub fn syscall_09786(p0: isize, p1: *mut perf_event_attr, p2: i32, p3: i32, p4: i32, p5: usize) -> isize;
    pub fn ioctl(p0: i32, p1: usize) -> i32;
    pub fn personality(p0: usize) -> i32;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock9to_time_tERKNS0_10time_pointIS1_NS0_8durationIxNS_5ratioILl1ELl1000000EEEEEEE"]
    pub fn to_time_t(p0: *const time_point<system_clock, microseconds>) -> isize;
    #[link_name = "_ZNSt4__Cr18condition_variable4waitERNS_11unique_lockINS_5mutexEEE"]
    pub fn wait_unique_lock_mutex_ref(p0: *mut condition_variable, p1: *mut unique_lock_mutex);
    #[link_name = "_ZNSt4__Cr13random_deviceC1ERKNS_12basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEEE"]
    pub fn __Cr_ctor_string_ref(p0: *mut random_device, p1: *const basic_string<i8>);
    #[link_name = "_ZNSt4__Cr13random_deviceD1Ev"]
    pub fn __Cr_dtor_e9b89(p0: *mut random_device);
    #[link_name = "_ZNSt4__Cr13random_deviceclEv"]
    pub fn call(p0: *mut random_device) -> u32;
    #[link_name = "_ZNSt4__Cr8ios_base4InitC1Ev"]
    pub fn __Cr_ctor_56029(p0: *mut ios_base_Init);
    #[link_name = "_ZNSt4__Cr8ios_base4InitD1Ev"]
    pub fn __Cr_dtor_32fa3(p0: *mut ios_base_Init);
}

unsafe extern "C" {
    pub fn __ctype_b_loc() -> *mut *const u16;
    pub fn __ctype_tolower_loc() -> *mut *const i32;
    pub fn __ctype_toupper_loc() -> *mut *const i32;
    pub fn dlsym(p0: *mut rt::c_void, p1: *const i8) -> *mut rt::c_void;
    pub fn __errno_location() -> *mut i32;
    pub fn backtrace(p0: *mut *mut rt::c_void, p1: i32) -> i32;
    pub fn backtrace_symbols(p0: *const *mut rt::c_void, p1: i32) -> *mut *mut i8;
    pub fn backtrace_symbols_fd(p0: *const *mut rt::c_void, p1: i32, p2: i32);
    #[link_name = "open64"]
    pub fn open64_a3272(p0: *const i8, p1: i32) -> i32;
    pub fn pthread_join(p0: usize, p1: *mut *mut rt::c_void) -> i32;
    pub fn pthread_self() -> usize;
    pub fn pthread_attr_init(p0: *mut pthread_attr_t) -> i32;
    pub fn pthread_attr_destroy(p0: *mut pthread_attr_t) -> i32;
    pub fn pthread_attr_setstacksize(p0: *mut pthread_attr_t, p1: usize) -> i32;
    pub fn pthread_attr_getstack(p0: *const pthread_attr_t, p1: *mut *mut rt::c_void, p2: *mut usize) -> i32;
    pub fn pthread_getattr_np(p0: usize, p1: *mut pthread_attr_t) -> i32;
    pub fn pthread_key_create(p0: *mut u32, p1: Option<unsafe extern "C" fn(*mut rt::c_void)>) -> i32;
    pub fn pthread_key_delete(p0: u32) -> i32;
    pub fn pthread_getspecific(p0: u32) -> *mut rt::c_void;
    pub fn pthread_setspecific(p0: u32, p1: *const rt::c_void) -> i32;
    pub fn sched_yield() -> i32;
    pub fn sem_init(p0: *mut sem_t, p1: i32, p2: u32) -> i32;
    pub fn sem_destroy(p0: *mut sem_t) -> i32;
    pub fn sem_wait(p0: *mut sem_t) -> i32;
    pub fn sem_timedwait(p0: *mut sem_t, p1: *const timespec) -> i32;
    pub fn sem_post(p0: *mut sem_t) -> i32;
    pub fn sigemptyset(p0: *mut __sigset_t) -> i32;
    pub fn sigaltstack(p0: *const stack_t, p1: *mut stack_t) -> i32;
    pub fn remove(p0: *const i8) -> i32;
    #[link_name = "tmpfile64"]
    pub fn tmpfile() -> *mut _IO_FILE;
    pub fn fclose(p0: *mut _IO_FILE) -> i32;
    pub fn fflush(p0: *mut _IO_FILE) -> i32;
    #[link_name = "fopen64"]
    pub fn fopen(p0: *const i8, p1: *const i8) -> *mut _IO_FILE;
    pub fn fopen64(p0: *const i8, p1: *const i8) -> *mut _IO_FILE;
    pub fn setbuf(p0: *mut _IO_FILE, p1: *mut i8);
    pub fn vfprintf(p0: *mut _IO_FILE, p1: *const i8, p2: *mut __va_list_tag) -> i32;
    pub fn fwrite(p0: *const rt::c_void, p1: usize, p2: usize, p3: *mut _IO_FILE) -> usize;
    pub fn fseek(p0: *mut _IO_FILE, p1: isize, p2: i32) -> i32;
    pub fn ftell(p0: *mut _IO_FILE) -> isize;
    pub fn ferror(p0: *mut _IO_FILE) -> i32;
    pub fn fileno(p0: *mut _IO_FILE) -> i32;
    pub fn strtod(p0: *const i8, p1: *mut *mut i8) -> f64;
    pub fn strtof(p0: *const i8, p1: *mut *mut i8) -> f32;
    pub fn strtol(p0: *const i8, p1: *mut *mut i8, p2: i32) -> isize;
    pub fn strtoul(p0: *const i8, p1: *mut *mut i8, p2: i32) -> usize;
    pub fn strtoll(p0: *const i8, p1: *mut *mut i8, p2: i32) -> i64;
    pub fn strtoull(p0: *const i8, p1: *mut *mut i8, p2: i32) -> u64;
    pub fn abort() -> !;
    pub fn exit(p0: i32) -> !;
    #[link_name = "mkstemp64"]
    pub fn mkstemp(p0: *mut i8) -> i32;
    pub fn strncpy(p0: *mut i8, p1: *const i8, p2: usize) -> *mut i8;
    pub fn strcmp(p0: *const i8, p1: *const i8) -> i32;
    pub fn strerror(p0: i32) -> *mut i8;
    pub fn time(p0: *mut isize) -> isize;
    pub fn localtime_r(p0: *const isize, p1: *mut tm) -> *mut tm;
    pub fn clock_gettime(p0: i32, p1: *mut timespec) -> i32;
    pub fn close(p0: i32) -> i32;
    pub fn write(p0: i32, p1: *const rt::c_void, p2: usize) -> isize;
    pub fn usleep(p0: u32) -> i32;
    pub fn _exit(p0: i32) -> !;
    pub fn sysconf(p0: i32) -> isize;
    pub fn getpid() -> i32;
    pub fn unlink(p0: *const i8) -> i32;
    #[link_name = "ftruncate64"]
    pub fn ftruncate(p0: i32, p1: isize) -> i32;
    #[link_name = "syscall"]
    pub fn syscall_c14d0(p0: isize) -> isize;
    #[link_name = "syscall"]
    pub fn syscall_3e46a(p0: isize, p1: i32, p2: *mut usize) -> isize;
    pub fn wcstod(p0: *const i32, p1: *mut *mut i32) -> f64;
    pub fn wcstof(p0: *const i32, p1: *mut *mut i32) -> f32;
    pub fn wcstol(p0: *const i32, p1: *mut *mut i32, p2: i32) -> isize;
    pub fn wcstoul(p0: *const i32, p1: *mut *mut i32, p2: i32) -> usize;
    pub fn wcstoll(p0: *const i32, p1: *mut *mut i32, p2: i32) -> i64;
    pub fn wcstoull(p0: *const i32, p1: *mut *mut i32, p2: i32) -> u64;
    pub fn __vsnprintf_chk(p0: *mut i8, p1: usize, p2: i32, p3: usize, p4: *const i8, p5: *mut __va_list_tag) -> i32;
    #[link_name = "fread"]
    pub fn __fread_alias(p0: *mut rt::c_void, p1: usize, p2: usize, p3: *mut _IO_FILE) -> usize;
    #[link_name = "read"]
    pub fn __read_alias(p0: i32, p1: *mut rt::c_void, p2: usize) -> isize;
    #[link_name = "mmap64"]
    pub fn mmap(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32, p4: i32, p5: isize) -> *mut rt::c_void;
    pub fn munmap(p0: *mut rt::c_void, p1: usize) -> i32;
    pub fn mprotect(p0: *mut rt::c_void, p1: usize, p2: i32) -> i32;
    pub fn madvise(p0: *mut rt::c_void, p1: usize, p2: i32) -> i32;
    pub fn mremap(p0: *mut rt::c_void, p1: usize, p2: usize, p3: i32, p4: *mut rt::c_void) -> *mut rt::c_void;
    #[link_name = "prctl"]
    pub fn prctl_f3d52(p0: i32, p1: i32, p2: *const rt::c_void, p3: usize, p4: *const i8) -> i32;
    #[link_name = "prctl"]
    pub fn prctl_dba91(p0: i32, p1: usize, p2: i32, p3: i32, p4: i32) -> i32;
    #[link_name = "getrlimit64"]
    pub fn getrlimit(p0: i32, p1: *mut rlimit) -> i32;
    pub fn getrusage(p0: i32, p1: *mut rusage) -> i32;
    pub fn setpriority(p0: i32, p1: u32, p2: i32) -> i32;
    #[link_name = "__fxstat64"]
    pub fn __fxstat(p0: i32, p1: i32, p2: *mut stat) -> i32;
    #[link_name = "__xstat64"]
    pub fn __xstat(p0: i32, p1: *const i8, p2: *mut stat) -> i32;
    pub fn gettimeofday(p0: *mut timeval, p1: *mut rt::c_void) -> i32;
    pub fn uname(p0: *mut utsname) -> i32;
    #[link_name = "_ZN4absl16raw_log_internal6RawLogENS_11LogSeverityEPKciS3_z"]
    pub fn RawLog_31c60(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8);
    #[link_name = "_ZN4absl16raw_log_internal6RawLogENS_11LogSeverityEPKciS3_z"]
    pub fn RawLog_41f1a(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8, p4: *const i8);
    #[link_name = "_ZN4absl16raw_log_internal6RawLogENS_11LogSeverityEPKciS3_z"]
    pub fn RawLog_bf69f(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8, p4: i64);
    #[link_name = "_ZN4absl13base_internal12SpinLockWaitEPNSt4__Cr6atomicIjEEiPKNS0_22SpinLockWaitTransitionENS0_14SchedulingModeE"]
    pub fn SpinLockWait(p0: *mut atomic_u32, p1: i32, p2: *const SpinLockWaitTransition, p3: SchedulingMode) -> u32;
    pub fn AbslInternalSpinLockWake(p0: *mut atomic_u32, p1: bool);
    #[link_name = "_ZN4absl13base_internal8StrErrorEi"]
    pub fn StrError(p0: *mut basic_string<i8>, p1: i32);
    #[link_name = "_ZN4absl13base_internal30CurrentThreadIdentityIfPresentEv"]
    pub fn CurrentThreadIdentityIfPresent() -> *mut ThreadIdentity;
    #[link_name = "_ZN4absl19ThrowStdLengthErrorEPKc"]
    pub fn ThrowStdLengthError(p0: *const i8) -> !;
    #[link_name = "_ZN4absl12DoIgnoreLeakEPKv"]
    pub fn DoIgnoreLeak(p0: *const rt::c_void);
    #[link_name = "_ZN4absl13GetStackTraceEPPvii"]
    pub fn GetStackTrace(p0: *mut *mut rt::c_void, p1: i32, p2: i32) -> i32;
    #[link_name = "_ZNK4absl4CordcvNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEEEv"]
    pub fn to_string(p0: *mut basic_string<i8>, p1: *const Cord);
    #[link_name = "_ZN4absl4Cord9InlineRep9UnrefTreeEv"]
    pub fn UnrefTree(p0: *mut Cord_InlineRep);
    #[link_name = "_ZN4absl4Cord15DestroyCordSlowEv"]
    pub fn DestroyCordSlow(p0: *mut Cord);
    #[link_name = "_ZNK4absl4Cord10EqualsImplERKS0_m"]
    pub fn EqualsImpl(p0: *const Cord, p1: *const Cord, p2: usize) -> bool;
    #[link_name = "_ZN4absl10CHexEscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn CHexEscape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, char_traits_i8>);
    #[link_name = "_ZN4absl13cord_internal16RefcountAndFlags17IncrementOverflowEv"]
    pub fn IncrementOverflow();
    #[link_name = "_ZN4absl13cord_internal9CordzInfo18MaybeTrackCordImplERNS0_10InlineDataERKS2_NS0_18CordzUpdateTracker16MethodIdentifierE"]
    pub fn MaybeTrackCordImpl(p0: *mut InlineData, p1: *const InlineData, p2: CordzUpdateTracker_MethodIdentifier);
    #[link_name = "_ZN4absl16strings_internal13OStringStreamC1EPNSt4__Cr12basic_stringIcNS2_11char_traitsIcEENS2_9allocatorIcEEEE"]
    pub fn ctor_string_ptr(p0: *mut OStringStream, p1: *mut basic_string<i8>);
    #[link_name = "_ZN4absl16strings_internal13OStringStreamD1Ev"]
    pub fn strings_internal_dtor(p0: *mut OStringStream);
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEjPc"]
    pub fn FastIntToBuffer_u32(p0: u32, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16strings_internal12AppendPiecesEPNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEESt16initializer_listINS1_17basic_string_viewIcS4_EEE"]
    pub fn AppendPieces(p0: *mut basic_string<i8>, p1: initializer_list_string_view);
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_"]
    pub fn StrCat(p0: *mut basic_string<i8>, p1: *const AlphaNum, p2: *const AlphaNum);
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_S2_"]
    pub fn StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
    );
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_S2_S2_"]
    pub fn StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref_AlphaNum(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
        p4: *const AlphaNum,
    );
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_"]
    pub fn StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
    );
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_SA_"]
    pub fn absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b68f7(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
    );
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_SA_SA_"]
    pub fn absl_StrAppend_string_ptr_AlphaNum_ref_AlphaNum_ref_AlphaNum_r_b9791(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
        p4: *const AlphaNum,
    );
    #[link_name = "_ZN4absl24synchronization_internal13KernelTimeoutC1ENS_8DurationE"]
    pub fn ctor_Duration(p0: *mut KernelTimeout, p1: crate::lib::third_party::abseil_cpp::absl::time::time::Duration);
    #[link_name = "_ZN4absl5Mutex4lockEv"]
    pub fn absl_lock(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex6unlockEv"]
    pub fn absl_unlock(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex8try_lockEv"]
    pub fn try_lock(p0: *mut Mutex) -> bool;
    #[link_name = "_ZN4absl5Mutex18ForgetDeadlockInfoEv"]
    pub fn ForgetDeadlockInfo(p0: *mut Mutex);
    #[link_name = "_ZN4absl7CondVar6SignalEv"]
    pub fn Signal(p0: *mut CondVar);
    #[link_name = "_ZN4absl7CondVar9SignalAllEv"]
    pub fn SignalAll(p0: *mut CondVar);
    #[link_name = "_ZN4absl7CondVar10WaitCommonEPNS_5MutexENS_24synchronization_internal13KernelTimeoutE"]
    pub fn WaitCommon(p0: *mut CondVar, p1: *mut Mutex, p2: usize) -> bool;
    #[link_name = "_ZN4absl3NowEv"]
    pub fn Now() -> Time;
    #[link_name = "_ZN6icu_786Locale7getRootEv"]
    pub fn getRoot() -> *const Locale;
    #[link_name = "_ZN6icu_7810UnicodeSetC1Ev"]
    pub fn icu_78_ctor_cbc22(p0: *mut UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSetC1ERKNS_13UnicodeStringER10UErrorCode"]
    pub fn ctor_UnicodeString_ref_UErrorCode_ref(p0: *mut UnicodeSet, p1: *const UnicodeString, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7810UnicodeSetD1Ev"]
    pub fn icu_78_dtor_d8ae0(p0: *mut UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSet3setEii"]
    pub fn set(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet12containsNoneEii"]
    pub fn containsNone_i32(p0: *const UnicodeSet, p1: i32, p2: i32) -> i8;
    #[link_name = "_ZN6icu_7810UnicodeSet3addEi"]
    pub fn add(p0: *mut UnicodeSet, p1: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet6removeEii"]
    pub fn remove_i32(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9removeAllERKS0_"]
    pub fn removeAll(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9closeOverEi"]
    pub fn closeOver(p0: *mut UnicodeSet, p1: i32) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet13getRangeCountEv"]
    pub fn getRangeCount(p0: *const UnicodeSet) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet13getRangeStartEi"]
    pub fn getRangeStart(p0: *const UnicodeSet, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet11getRangeEndEi"]
    pub fn getRangeEnd(p0: *const UnicodeSet, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString8char32AtEi"]
    pub fn char32At(p0: *const UnicodeString, p1: i32) -> i32;
    #[link_name = "_ZN6icu_7813UnicodeString7toUpperERKNS_6LocaleE"]
    pub fn toUpper(p0: *mut UnicodeString, p1: *const Locale) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeStringC1Ei"]
    pub fn ctor_i32(p0: *mut UnicodeString, p1: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKc"]
    pub fn icu_78_ctor_i8_ptr_e511e(p0: *mut UnicodeString, p1: *const i8);
    #[link_name = "_ZN6icu_7813UnicodeStringD1Ev"]
    pub fn icu_78_dtor_7fb41(p0: *mut UnicodeString);
    #[link_name = "_ZNSt9exceptionD1Ev"]
    pub fn std__dtor_3cda0(p0: *mut exception);
    #[link_name = "_ZNSt4__Cr13__hash_memoryEPKvm"]
    pub fn __hash_memory(p0: *const rt::c_void, p1: usize) -> usize;
    #[link_name = "_ZNSt4__Cr12__next_primeEm"]
    pub fn __next_prime(p0: usize) -> usize;
    #[link_name = "_ZNSt4__Cr6localeC1Ev"]
    pub fn __Cr_ctor_07354(p0: *mut locale);
    #[link_name = "_ZNSt4__Cr6localeC1ERKS0_"]
    pub fn ctor_locale_ref(p0: *mut locale, p1: *const locale);
    #[link_name = "_ZNSt4__Cr6localeD1Ev"]
    pub fn __Cr_dtor_6aa4e(p0: *mut locale);
    #[link_name = "_ZNKSt4__Cr6locale9has_facetERNS0_2idE"]
    pub fn has_facet(p0: *const locale, p1: *mut locale_id) -> bool;
    #[link_name = "_ZNKSt4__Cr6locale9use_facetERNS0_2idE"]
    pub fn use_facet(p0: *const locale, p1: *mut locale_id) -> *const locale_facet;
    #[link_name = "_ZNSt4__Cr14__shared_countD1Ev"]
    pub fn __Cr_dtor_18b25(p0: *mut __shared_count);
    #[link_name = "_ZNSt4__Cr19__shared_weak_countD1Ev"]
    pub fn __Cr_dtor_ae4bc(p0: *mut __shared_weak_count);
    #[link_name = "_ZNSt4__Cr19__shared_weak_count14__release_weakEv"]
    pub fn __release_weak(p0: *mut __shared_weak_count);
    #[link_name = "_ZNKSt4__Cr19__shared_weak_count13__get_deleterERKSt9type_info"]
    pub fn __get_deleter(p0: *const __shared_weak_count, p1: *const type_info) -> *const rt::c_void;
    #[link_name = "_ZNSt20bad_array_new_lengthC1Ev"]
    pub fn std__ctor(p0: *mut bad_array_new_length);
    #[link_name = "_ZNSt20bad_array_new_lengthD1Ev"]
    pub fn std__dtor_15e62(p0: *mut bad_array_new_length);
    #[link_name = "_ZNSt4__Cr22__libcpp_verbose_abortEPKcz"]
    pub fn __libcpp_verbose_abort_ade8d(p0: *const i8) -> !;
    #[link_name = "_ZNSt4__Cr22__libcpp_verbose_abortEPKcz"]
    pub fn __libcpp_verbose_abort_87ddb(p0: *const i8, p1: *const i8) -> !;
    pub fn wcslen(p0: *const i32) -> usize;
    pub fn wmemcmp(p0: *const i32, p1: *const i32, p2: usize) -> i32;
    pub fn wmemchr(p0: *const i32, p1: i32, p2: usize) -> *mut i32;
    #[link_name = "_ZNKSt4__Cr8ios_base6getlocEv"]
    pub fn getloc(p0: *mut locale, p1: *const ios_base);
    #[link_name = "_ZNSt4__Cr8ios_baseD1Ev"]
    pub fn __Cr_dtor_b271e(p0: *mut ios_base);
    #[link_name = "_ZNSt4__Cr8ios_base5clearEj"]
    pub fn clear(p0: *mut ios_base, p1: u32);
    #[link_name = "_ZNSt4__Cr8ios_base33__set_badbit_and_consider_rethrowEv"]
    pub fn __set_badbit_and_consider_rethrow(p0: *mut ios_base);
    #[link_name = "_ZNSt4__Cr8ios_base4initEPv"]
    pub fn init(p0: *mut ios_base, p1: *mut rt::c_void);
    #[link_name = "_ZNSt11logic_errorC1EPKc"]
    pub fn std__ctor_i8_ptr(p0: *mut logic_error, p1: *const i8);
    #[link_name = "_ZNSt11logic_errorD1Ev"]
    pub fn std__dtor_78e6b(p0: *mut logic_error);
    #[link_name = "_ZNSt16invalid_argumentD1Ev"]
    pub fn std__dtor_9f665(p0: *mut invalid_argument);
    #[link_name = "_ZNSt12length_errorD1Ev"]
    pub fn std__dtor_1fd73(p0: *mut length_error);
    #[link_name = "_ZNSt12out_of_rangeD1Ev"]
    pub fn std__dtor_ecd49(p0: *mut out_of_range);
    pub fn __cxa_demangle(p0: *const i8, p1: *mut i8, p2: *mut usize, p3: *mut i32) -> *mut i8;
    #[link_name = "_ZN7simdutf25base64_length_from_binaryEmNS_14base64_optionsE"]
    pub fn base64_length_from_binary(p0: usize, p1: base64_options) -> usize;
    #[link_name = "_ZN7simdutf16binary_to_base64EPKcmPcNS_14base64_optionsE"]
    pub fn binary_to_base64(p0: *const i8, p1: usize, p2: *mut i8, p3: base64_options) -> usize;
    fn address_of__ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E() -> *mut rt::c_void;
    fn address_of__ZN4absl12log_internal9kCharNullE() -> *mut rt::c_void;
    fn address_of__ZN4absl14ascii_internal13kPropertyBitsE() -> *mut rt::c_void;
    fn address_of__ZN4absl15random_internal26gaussian_distribution_base3zg_E() -> *mut rt::c_void;
    fn address_of__ZN4absl16raw_log_internal21internal_log_functionE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr3cinE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr4cerrE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr4clogE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr4coutE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr5ctypeIcE2idE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr7collateIcE2idE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE() -> *mut rt::c_void;
    fn address_of__ZNSt4__Cr8numpunctIcE2idE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTVN4absl14flags_internal8FlagImplE() -> *mut rt::c_void;
    fn address_of__ZTVN4absl15CommandLineFlagE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_7811ReplaceableE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_7813FieldPositionE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_7813UnicodeStringE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_7814FormattedValueE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_786Locale8IteratorE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_786number15FormattedNumberE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_786number20FormattedNumberRangeE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_787UObjectE() -> *mut rt::c_void;
    fn address_of__ZTVN6icu_788ByteSinkE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr14__shared_countE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr17__assoc_sub_stateE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr17bad_function_callE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr19__shared_weak_countE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr8ios_baseE() -> *mut rt::c_void;
    fn address_of__ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE() -> *mut rt::c_void;
    fn address_of__ZTVSt12length_error() -> *mut rt::c_void;
    fn address_of__ZTVSt12out_of_range() -> *mut rt::c_void;
    fn address_of__ZTVSt16invalid_argument() -> *mut rt::c_void;
    fn address_of__ZTVSt19bad_optional_access() -> *mut rt::c_void;
    fn address_of__ZTVSt9exception() -> *mut rt::c_void;
    fn address_of___libc_stack_end() -> *mut rt::c_void;
    fn address_of_environ() -> *mut rt::c_void;
    pub fn address_of_pkey_alloc() -> *mut rt::c_void;
    pub fn address_of_pkey_free() -> *mut rt::c_void;
    pub fn address_of_pkey_get() -> *mut rt::c_void;
    pub fn address_of_pkey_mprotect() -> *mut rt::c_void;
    pub fn address_of_pkey_set() -> *mut rt::c_void;
    fn address_of_stderr() -> *mut rt::c_void;
    fn address_of_stdin() -> *mut rt::c_void;
    fn address_of_stdout() -> *mut rt::c_void;
    fn address_of_v8_Default_embedded_blob_code_() -> *mut rt::c_void;
    fn address_of_v8_Default_embedded_blob_code_size_() -> *mut rt::c_void;
    fn address_of_v8_Default_embedded_blob_data_() -> *mut rt::c_void;
    fn address_of_v8_Default_embedded_blob_data_size_() -> *mut rt::c_void;
    fn address_of_v8r_ea89a7687e07fea5() -> *mut rt::c_void;
    fn address_of_v8r_ecb62229be5677b2() -> *mut rt::c_void;
}

pub static __libc_stack_end: rt::Extern<*mut rt::c_void> = rt::Extern::new(address_of___libc_stack_end);

#[cfg(feature = "v8")]
pub static v8_Default_embedded_blob_code_: rt::ExternConst<[u8; 0]> =
    rt::ExternConst::new(address_of_v8_Default_embedded_blob_code_);

#[cfg(feature = "v8")]
pub static v8_Default_embedded_blob_code_size_: rt::Extern<u32> =
    rt::Extern::new(address_of_v8_Default_embedded_blob_code_size_);

#[cfg(feature = "v8")]
pub static v8_Default_embedded_blob_data_: rt::ExternConst<[u8; 0]> =
    rt::ExternConst::new(address_of_v8_Default_embedded_blob_data_);

#[cfg(feature = "v8")]
pub static v8_Default_embedded_blob_data_size_: rt::Extern<u32> =
    rt::Extern::new(address_of_v8_Default_embedded_blob_data_size_);

#[cfg(feature = "unittests")]
pub static kArray: rt::ExternConst<[i8; 16384]> = rt::ExternConst::new(address_of_v8r_ecb62229be5677b2);

#[cfg(feature = "unittests")]
pub static SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data: rt::Extern<
    SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_TestData,
> = rt::Extern::new(address_of_v8r_ea89a7687e07fea5);

#[cfg(feature = "v8")]
pub static stdin: rt::Extern<*mut _IO_FILE> = rt::Extern::new(address_of_stdin);

pub static stdout: rt::Extern<*mut _IO_FILE> = rt::Extern::new(address_of_stdout);

pub static stderr: rt::Extern<*mut _IO_FILE> = rt::Extern::new(address_of_stderr);

#[cfg(feature = "v8")]
pub static environ: rt::Extern<*mut *mut i8> = rt::Extern::new(address_of_environ);

pub static internal_log_function: rt::Extern<base_internal_AtomicHook_fn_ec1d5> =
    rt::Extern::new(address_of__ZN4absl16raw_log_internal21internal_log_functionE);

#[cfg(feature = "unittests")]
pub static CommandLineFlag_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN4absl15CommandLineFlagE);

#[cfg(feature = "unittests")]
pub static FlagImpl_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN4absl14flags_internal8FlagImplE);

#[cfg(feature = "unittests")]
pub static kCharNull: rt::ExternConst<__Cr_array_b7f31<i8, 7>> =
    rt::ExternConst::new(address_of__ZN4absl12log_internal9kCharNullE);

#[cfg(feature = "unittests")]
pub static zg_: rt::ExternConst<gaussian_distribution_base_Tables> =
    rt::ExternConst::new(address_of__ZN4absl15random_internal26gaussian_distribution_base3zg_E);

#[cfg(feature = "unittests")]
pub static kPropertyBits: rt::ExternConst<[u8; 256]> =
    rt::ExternConst::new(address_of__ZN4absl14ascii_internal13kPropertyBitsE);

#[cfg(feature = "v8")]
pub static ByteSink_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_788ByteSinkE);

#[cfg(feature = "v8")]
pub static Locale_Iterator__VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_786Locale8IteratorE);

#[cfg(feature = "v8")]
pub static Replaceable_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7811ReplaceableE);

#[cfg(feature = "v8")]
pub static UnicodeString_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7813UnicodeStringE);

#[cfg(feature = "v8")]
pub static UObject_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_787UObjectE);

#[cfg(feature = "v8")]
pub static FieldPosition_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7813FieldPositionE);

#[cfg(feature = "v8")]
pub static FormattedNumber_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVN6icu_786number15FormattedNumberE);

#[cfg(feature = "v8")]
pub static FormattedValue_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7814FormattedValueE);

#[cfg(feature = "v8")]
pub static FormattedNumberRange_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVN6icu_786number20FormattedNumberRangeE);

pub static exception_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt9exception);

#[cfg(feature = "torque_base")]
pub static bad_function_call_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr17bad_function_callE);

pub static __Cr_id_81c23: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE);

#[cfg(feature = "v8")]
pub static __Cr_id_f5978: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr7collateIcE2idE);

pub static __Cr_id_c2e2e: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr5ctypeIcE2idE);

#[cfg(feature = "tests")]
pub static __Cr_id_5d192: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr8numpunctIcE2idE);

#[cfg(feature = "testing")]
pub static __Cr_id_05f96: rt::Extern<locale_id> =
    rt::Extern::new(address_of__ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE);

pub static __Cr_id_1da5b: rt::Extern<locale_id> =
    rt::Extern::new(address_of__ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE);

pub static __shared_count_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVNSt4__Cr14__shared_countE);

pub static __shared_weak_count_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr19__shared_weak_countE);

#[cfg(feature = "torque_base")]
pub static bad_optional_access_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt19bad_optional_access);

pub static ostream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE);

pub static filebuf_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE);

pub static ifstream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE);

pub static ofstream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE);

#[cfg(feature = "unittests")]
pub static __assoc_sub_state_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr17__assoc_sub_stateE);

pub static ios_base_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVNSt4__Cr8ios_baseE);

pub static ios_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE);

pub static cin: rt::Extern<istream> = rt::Extern::new(address_of__ZNSt4__Cr3cinE);

pub static cout: rt::Extern<ostream> = rt::Extern::new(address_of__ZNSt4__Cr4coutE);

pub static cerr: rt::Extern<ostream> = rt::Extern::new(address_of__ZNSt4__Cr4cerrE);

#[cfg(feature = "benchmarks")]
pub static clog: rt::Extern<ostream> = rt::Extern::new(address_of__ZNSt4__Cr4clogE);

pub static stringbuf_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

#[cfg(feature = "v8")]
pub static istringstream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static ostringstream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static stringstream_VTT: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static invalid_argument_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt16invalid_argument);

pub static length_error_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt12length_error);

pub static out_of_range_VTABLE: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt12out_of_range);

pub static streambuf_VTABLE: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE);

#[cfg(feature = "v8")]
pub static zero_segment_size_: rt::Extern<usize> =
    rt::Extern::new(address_of__ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E);

pub unsafe fn pkey_alloc(p0: u32, p1: u32) -> i32 {
    unsafe extern "C" {
        fn weak_pkey_alloc(p0: u32, p1: u32) -> i32;
    }
    weak_pkey_alloc(p0, p1)
}

pub unsafe fn pkey_set(p0: i32, p1: u32) -> i32 {
    unsafe extern "C" {
        fn weak_pkey_set(p0: i32, p1: u32) -> i32;
    }
    weak_pkey_set(p0, p1)
}

pub unsafe fn pkey_get(p0: i32) -> i32 {
    unsafe extern "C" {
        fn weak_pkey_get(p0: i32) -> i32;
    }
    weak_pkey_get(p0)
}

pub unsafe fn pkey_free(p0: i32) -> i32 {
    unsafe extern "C" {
        fn weak_pkey_free(p0: i32) -> i32;
    }
    weak_pkey_free(p0)
}

pub unsafe fn pkey_mprotect(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32) -> i32 {
    unsafe extern "C" {
        fn weak_pkey_mprotect(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32) -> i32;
    }
    weak_pkey_mprotect(p0, p1, p2, p3)
}

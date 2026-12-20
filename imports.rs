use crate::opaque;
use crate::builtin::__va_list_tag;
use crate::copies::lib::istream::basic_istream;
use crate::lib::locale_dir;
use crate::lib::absl::base::internal::atomic_hook::AtomicHook_3;
use crate::lib::absl::base::internal::scheduling_mode::SchedulingMode;
use crate::lib::absl::base::internal::spinlock_wait::SpinLockWaitTransition;
use crate::lib::absl::base::internal::thread_identity::ThreadIdentity;
use crate::lib::absl::base::log_severity::LogSeverity;
use crate::lib::absl::numeric::int128::int128;
use crate::lib::absl::strings::cord::{Cord, InlineRep};
use crate::lib::absl::strings::internal::cord_internal::InlineData;
use crate::lib::absl::strings::internal::cordz_update_tracker::MethodIdentifier;
use crate::lib::absl::strings::internal::ostringstream::OStringStream;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::synchronization::internal::kernel_timeout::KernelTimeout;
use crate::lib::absl::synchronization::mutex::{CondVar, Mutex, OnDeadlockCycle};
use crate::lib::absl::time::time::Time;
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::__less;
use crate::lib::array::array;
use crate::lib::atomic::AtomicU32;
use crate::lib::charconv::{chars_format, to_chars_result};
use crate::lib::exception::{exception, exception_ptr};
use crate::lib::functional::bad_function_call;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::ios::{IosBaseInit, ios_base, ios_base_event};
use crate::lib::locale_dir::{locale_facet, locale_id};
use crate::lib::memory::{__shared_count, __shared_weak_count, __sp_mut};
use crate::lib::new::bad_array_new_length;
use crate::lib::optional::bad_optional_access;
use crate::lib::ostream::basic_ostream;
use crate::lib::stdexcept::{invalid_argument, length_error, logic_error, out_of_range};
use crate::lib::string::{CharTraitsI8, CharTraitsU16, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::system_error::{error_category, error_code};
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, LocaleIterator};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::{EInvariant, UnicodeString};
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::simdutf::simdutf::{base64_options, last_chunk_handling_options, result};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::PairStringViewBasicStringViewStringView;
use crate::lib::vector::{VectorF64Allocator, VectorF64PairAllocator, VectorI8PtrAllocator};
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::{pthread_attr_t, pthread_mutexattr_t};
use crate::lib::x86_64_linux_gnu::bits::resource::{__rlimit_resource, rlimit};
use crate::lib::x86_64_linux_gnu::bits::semaphore::sem_t;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::bits::types::sigset_t::__sigset_t;
use crate::lib::x86_64_linux_gnu::bits::types::stack_t::stack_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::bits::types::struct_rusage::rusage;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::lib::x86_64_linux_gnu::sys::utsname::utsname;
use crate::opaque::{
    Duration, Instant, LogMessageData, ParsedDate, ParsedDateTime, ParsedZonedDateTime, PlainDate, PlainDateTime,
    PlainMonthDay, PlainTime, PlainYearMonth, Provider, UEnumeration, UResourceBundle, ZonedDateTime, __dirstream,
};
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
use crate::lib::condition_variable::condition_variable;
#[cfg(feature = "testing")]
use crate::lib::filesystem::{copy_options, directory_entry, directory_iterator, directory_options, file_status, path};
#[cfg(feature = "testing")]
use crate::lib::netdb::addrinfo;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::mutex::unique_lock;
#[cfg(feature = "unittests")]
use crate::lib::absl::flags::commandlineflag::CommandLineFlag;
#[cfg(feature = "unittests")]
use crate::lib::absl::flags::internal::flag::FlagImpl;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::check_op::CheckOpMessageBuilder;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal, OstreamView};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::gaussian_distribution::GaussianDistributionBaseTables;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::internal::randen::Randen;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::internal::stringify_sink::StringifySink;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_split::ByChar;
#[cfg(feature = "unittests")]
use crate::lib::filesystem::recursive_directory_iterator;
#[cfg(feature = "unittests")]
use crate::lib::future::__assoc_sub_state;
#[cfg(feature = "unittests")]
use crate::lib::glob::glob_t;
#[cfg(feature = "unittests")]
use crate::lib::json::reader::{CharReader, CharReaderBuilder};
#[cfg(feature = "unittests")]
use crate::lib::json::value::{Value, ValueType};
#[cfg(feature = "unittests")]
use crate::lib::json::writer::{StreamWriterBuilder, StreamWriterFactory};
#[cfg(feature = "unittests")]
use crate::lib::setjmp::__jmp_buf_tag;
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorUnrecognizedFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::platform::platform_unittest::TestData;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::bind::{Streamable, UntypedFormatSpecImpl};
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::extension::{
    FormatConversionSpecImpl, FormatRawSinkImpl, FormatSinkImpl,
};
#[cfg(feature = "v8")]
use crate::lib::chrono::{DurationI64Micro, DurationI64Nano, system_clock, time_point};
#[cfg(feature = "v8")]
use crate::lib::mutex::mutex;
#[cfg(feature = "v8")]
use crate::lib::openssl::sha2::sha256_state_st;
#[cfg(feature = "v8")]
use crate::lib::random::random_device;
#[cfg(feature = "v8")]
use crate::lib::regex::{__match_any_but_newline, __state};
#[cfg(feature = "v8")]
use crate::lib::spawn::{posix_spawn_file_actions_t, posix_spawnattr_t};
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
    LocaleMatcher, LocaleMatcherBuilder, LocaleMatcherResult,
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
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, EDaysOfWeek};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::currunit::CurrencyUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::{DateFormat, EStyle};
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
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{EDisplayType, TimeZone};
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::CapiAnyCalendarKind;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::CapiArithmeticOverflow;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::CapiDifferenceSettings;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::CapiDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::CapiDisplayCalendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::CapiDisplayOffset;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::CapiDisplayTimeZone;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::{
    TemporalRsDurationAddResult, TemporalRsDurationCompareWithProviderResult, TemporalRsDurationCreateResult,
    TemporalRsDurationFromPartialDurationResult, TemporalRsDurationFromUtf16Result, TemporalRsDurationFromUtf8Result,
    TemporalRsDurationRoundWithProviderResult, TemporalRsDurationSubtractResult, TemporalRsDurationToStringResult,
    TemporalRsDurationTotalWithProviderResult,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::CapiI128Nanoseconds;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::{
    TemporalRsInstantAddResult, TemporalRsInstantFromEpochMillisecondsResult, TemporalRsInstantFromUtf16Result,
    TemporalRsInstantFromUtf8Result, TemporalRsInstantRoundResult, TemporalRsInstantSinceResult,
    TemporalRsInstantSubtractResult, TemporalRsInstantToIxdtfStringWithProviderResult,
    TemporalRsInstantToZonedDateTimeIsoWithProviderResult, TemporalRsInstantTryNewResult, TemporalRsInstantUntilResult,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::CapiOffsetDisambiguation;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::{TemporalRsOwnedRelativeToFromUtf16WithProviderResult,
TemporalRsOwnedRelativeToFromUtf8WithProviderResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::{TemporalRsParsedDateFromUtf16Result,
    TemporalRsParsedDateFromUtf8Result, TemporalRsParsedDateMonthDayFromUtf16Result, TemporalRsParsedDateMonthDayFromUtf8Result,
TemporalRsParsedDateYearMonthFromUtf16Result, TemporalRsParsedDateYearMonthFromUtf8Result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::{TemporalRsParsedDateTimeFromUtf16Result,
TemporalRsParsedDateTimeFromUtf8Result};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::{TemporalRsParsedZonedDateTimeFromUtf16WithProviderResult,
TemporalRsParsedZonedDateTimeFromUtf8WithProviderResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDateOption};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::CapiPartialDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::CapiPartialDuration;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::CapiPartialTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::CapiPartialZonedDateTime;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::{
    TemporalRsPlainDateAddResult, TemporalRsPlainDateEpochMsForUtcResult, TemporalRsPlainDateFromParsedResult,
    TemporalRsPlainDateFromPartialResult, TemporalRsPlainDateSinceResult, TemporalRsPlainDateSubtractResult,
    TemporalRsPlainDateToPlainDateTimeResult, TemporalRsPlainDateToPlainMonthDayResult,
    TemporalRsPlainDateToPlainYearMonthResult, TemporalRsPlainDateToZonedDateTimeWithProviderResult,
    TemporalRsPlainDateTryNewResult, TemporalRsPlainDateUntilResult, TemporalRsPlainDateWithResult,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::{TemporalRsPlainDateTimeAddResult,
    TemporalRsPlainDateTimeEpochMsForUtcResult, TemporalRsPlainDateTimeFromParsedResult, TemporalRsPlainDateTimeFromPartialResult,
    TemporalRsPlainDateTimeRoundResult, TemporalRsPlainDateTimeSinceResult, TemporalRsPlainDateTimeSubtractResult, TemporalRsPlainDateTimeToIxdtfStringResult,
    TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult, TemporalRsPlainDateTimeTryNewResult, TemporalRsPlainDateTimeUntilResult,
TemporalRsPlainDateTimeWithResult, TemporalRsPlainDateTimeWithTimeResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::{TemporalRsPlainMonthDayEpochMsForUtcResult,
    TemporalRsPlainMonthDayFromParsedResult, TemporalRsPlainMonthDayFromPartialResult, TemporalRsPlainMonthDayToPlainDateResult,
TemporalRsPlainMonthDayTryNewWithOverflowResult, TemporalRsPlainMonthDayWithResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::{
    TemporalRsPlainTimeAddResult, TemporalRsPlainTimeEpochMsForUtcResult, TemporalRsPlainTimeFromPartialResult,
    TemporalRsPlainTimeFromUtf16Result, TemporalRsPlainTimeFromUtf8Result, TemporalRsPlainTimeRoundResult,
    TemporalRsPlainTimeSinceResult, TemporalRsPlainTimeSubtractResult, TemporalRsPlainTimeToIxdtfStringResult,
    TemporalRsPlainTimeTryNewResult, TemporalRsPlainTimeUntilResult, TemporalRsPlainTimeWithResult,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::{TemporalRsPlainYearMonthAddResult,
    TemporalRsPlainYearMonthEpochMsForUtcResult, TemporalRsPlainYearMonthFromParsedResult, TemporalRsPlainYearMonthFromPartialResult,
    TemporalRsPlainYearMonthSinceResult, TemporalRsPlainYearMonthSubtractResult, TemporalRsPlainYearMonthToPlainDateResult, TemporalRsPlainYearMonthTryNewWithOverflowResult,
TemporalRsPlainYearMonthUntilResult, TemporalRsPlainYearMonthWithResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::TemporalRsProviderNewZoneinfo64Result;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::RelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::CapiRoundingOptions;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::Sign;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    CapiTimeZone, TemporalRsTimeZoneIdentifierWithProviderResult,
    TemporalRsTimeZoneTryFromIdentifierStrWithProviderResult, TemporalRsTimeZoneTryFromOffsetStrResult,
    TemporalRsTimeZoneTryFromStrWithProviderResult, TemporalRsTimeZoneUtcWithProviderResult, TimeZoneOption,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::CapiToStringRoundingOptions;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::CapiTransitionDirection;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::CapiUnit;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::{TemporalRsZonedDateTimeAddWithProviderResult,
    TemporalRsZonedDateTimeEqualsWithProviderResult, TemporalRsZonedDateTimeFromParsedWithProviderResult, TemporalRsZonedDateTimeFromPartialWithProviderResult,
    TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult, TemporalRsZonedDateTimeHoursInDayWithProviderResult, TemporalRsZonedDateTimeOffsetResult,
    TemporalRsZonedDateTimeRoundWithProviderResult, TemporalRsZonedDateTimeSinceWithProviderResult, TemporalRsZonedDateTimeStartOfDayWithProviderResult,
    TemporalRsZonedDateTimeSubtractWithProviderResult, TemporalRsZonedDateTimeToIxdtfStringWithProviderResult, TemporalRsZonedDateTimeTryNewWithProviderResult,
    TemporalRsZonedDateTimeUntilWithProviderResult, TemporalRsZonedDateTimeWithPlainTimeAndProviderResult, TemporalRsZonedDateTimeWithTimezoneWithProviderResult,
TemporalRsZonedDateTimeWithWithProviderResult};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, DiplomatU32View, DiplomatWrite};
#[cfg(feature = "v8")]
use crate::lib::thread::{__thread_specific_ptr, __thread_struct, thread};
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
    pub fn fcntl_2(p0: i32, p1: i32, p2: i32) -> i32;
    #[link_name = "open64"]
    pub fn open64_2(p0: *const i8, p1: i32, p2: i32) -> i32;
    pub fn malloc_usable_size(p0: *mut rt::c_void) -> usize;
    pub fn kill(p0: i32, p1: i32) -> i32;
    pub fn raise(p0: i32) -> i32;
    pub fn sigaddset(p0: *mut __sigset_t, p1: i32) -> i32;
    pub fn posix_spawn_file_actions_init(p0: *mut posix_spawn_file_actions_t) -> i32;
    pub fn posix_spawn_file_actions_destroy(p0: *mut posix_spawn_file_actions_t) -> i32;
    pub fn posix_spawn_file_actions_adddup2(p0: *mut posix_spawn_file_actions_t, p1: i32, p2: i32) -> i32;
    pub fn fdopen(p0: i32, p1: *const i8) -> *mut IOFILE;
    pub fn setvbuf(p0: *mut IOFILE, p1: *mut i8, p2: i32, p3: usize) -> i32;
    pub fn fputc(p0: i32, p1: *mut IOFILE) -> i32;
    pub fn fputs(p0: *const i8, p1: *mut IOFILE) -> i32;
    pub fn rewind(p0: *mut IOFILE);
    pub fn feof(p0: *mut IOFILE) -> i32;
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
    pub fn log_with_x(p0: f64) -> f64;
    pub fn exp2(p0: f64) -> f64;
    #[link_name = "log2"]
    pub fn log2_with_x(p0: f64) -> f64;
    pub fn nextafter(p0: f64, p1: f64) -> f64;
    pub fn memfd_create(p0: *const i8, p1: u32) -> i32;
    #[link_name = "poll"]
    pub fn __poll_alias(p0: *mut pollfd, p1: usize, p2: i32) -> i32;
    pub fn pthread_sigmask(p0: i32, p1: *const __sigset_t, p2: *mut __sigset_t) -> i32;
    pub fn pthread_kill(p0: usize, p1: i32) -> i32;
    #[link_name = "fgets"]
    pub fn __fgets_alias(p0: *mut i8, p1: i32, p2: *mut IOFILE) -> *mut i8;
    pub fn socket(p0: i32, p1: i32, p2: i32) -> i32;
    pub fn connect(p0: i32, p1: *const sockaddr, p2: u32) -> i32;
    pub fn mkdir(p0: *const i8, p1: u32) -> i32;
    pub fn waitpid(p0: i32, p1: *mut i32, p2: i32) -> i32;
    #[link_name = "_ZN4absl13base_internal19NominalCPUFrequencyEv"]
    pub fn nominal_cpu_frequency() -> f64;
    #[link_name = "_ZN4absl18ThrowStdOutOfRangeEPKc"]
    pub fn throw_std_out_of_range(p0: *const i8) -> !;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_string(
        p0: *const basic_string<i8>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEPKcNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_str(p0: *const i8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEfNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_f32(p0: f32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEdNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_f64(p0: f64, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEhNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_u8(p0: u8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEtNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_u16(p0: u16, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEiNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_i32(p0: i32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEjNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_u32(p0: u32, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEmNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_usize(p0: usize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZNK4absl19str_format_internal10Streamable5PrintERNSt4__Cr13basic_ostreamIcNS2_11char_traitsIcEEEE"]
    pub fn print(p0: *const Streamable, p1: *mut basic_ostream) -> *mut basic_ostream;
    #[link_name = "_ZN4absl29SetMutexDeadlockDetectionModeENS_15OnDeadlockCycleE"]
    pub fn set_mutex_deadlock_detection_mode(p0: OnDeadlockCycle);
    #[link_name = "SHA256_Init"]
    pub fn sha256_init(p0: *mut sha256_state_st) -> i32;
    #[link_name = "SHA256_Update"]
    pub fn sha256_update(p0: *mut sha256_state_st, p1: *const rt::c_void, p2: usize) -> i32;
    #[link_name = "SHA256_Final"]
    pub fn sha256_final(p0: *mut u8, p1: *mut sha256_state_st) -> i32;
    #[link_name = "SHA256"]
    pub fn sha256(p0: *const u8, p1: usize, p2: *mut u8) -> *mut u8;
    #[link_name = "udata_getRawMemory_78"]
    pub fn udata_get_raw_memory_78(p0: *const UDataMemory) -> *const rt::c_void;
    #[link_name = "_ZN6icu_7813BreakIterator18createWordInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_word_instance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator18createLineInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_line_instance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator23createCharacterInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_character_instance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_7813BreakIterator22createSentenceInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_sentence_instance(p0: *const Locale, p1: *mut UErrorCode) -> *mut BreakIterator;
    #[link_name = "_ZN6icu_788ByteSinkD1Ev"]
    pub fn destroy_5(p0: *mut ByteSink);
    #[link_name = "_ZN6icu_788ByteSink15GetAppendBufferEiiPciPi"]
    pub fn get_append_buffer(p0: *mut ByteSink, p1: i32, p2: i32, p3: *mut i8, p4: i32, p5: *mut i32) -> *mut i8;
    #[link_name = "_ZN6icu_788ByteSink5FlushEv"]
    pub fn flush_2(p0: *mut ByteSink);
    #[link_name = "_ZN6icu_7813LocaleBuilderC1Ev"]
    pub fn construct_2(p0: *mut LocaleBuilder);
    #[link_name = "_ZN6icu_7813LocaleBuilderD1Ev"]
    pub fn destroy_6(p0: *mut LocaleBuilder);
    #[link_name = "_ZN6icu_7813LocaleBuilder9setLocaleERKNS_6LocaleE"]
    pub fn set_locale(p0: *mut LocaleBuilder, p1: *const Locale) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder14setLanguageTagENS_11StringPieceE"]
    pub fn set_language_tag(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder11setLanguageENS_11StringPieceE"]
    pub fn set_language(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder9setScriptENS_11StringPieceE"]
    pub fn set_script(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder9setRegionENS_11StringPieceE"]
    pub fn set_region(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder10setVariantENS_11StringPieceE"]
    pub fn set_variant(p0: *mut LocaleBuilder, p1: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder23setUnicodeLocaleKeywordENS_11StringPieceES1_"]
    pub fn set_unicode_locale_keyword(p0: *mut LocaleBuilder, p1: StringPiece, p2: StringPiece) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder15clearExtensionsEv"]
    pub fn clear_extensions(p0: *mut LocaleBuilder) -> *mut LocaleBuilder;
    #[link_name = "_ZN6icu_7813LocaleBuilder5buildER10UErrorCode"]
    pub fn build(p0: *mut Locale, p1: *mut LocaleBuilder, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcher6ResultD1Ev"]
    pub fn destroy_7(p0: *mut LocaleMatcherResult);
    #[link_name = "_ZNK6icu_7813LocaleMatcher6Result18makeResolvedLocaleER10UErrorCode"]
    pub fn make_resolved_locale(p0: *mut Locale, p1: *const LocaleMatcherResult, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcher7BuilderD1Ev"]
    pub fn destroy_8(p0: *mut LocaleMatcherBuilder);
    #[link_name = "_ZN6icu_7813LocaleMatcher7Builder18addSupportedLocaleERKNS_6LocaleE"]
    pub fn add_supported_locale(p0: *mut LocaleMatcherBuilder, p1: *const Locale) -> *mut LocaleMatcherBuilder;
    #[link_name = "_ZN6icu_7813LocaleMatcher7Builder16setDefaultLocaleEPKNS_6LocaleE"]
    pub fn set_default_locale(p0: *mut LocaleMatcherBuilder, p1: *const Locale) -> *mut LocaleMatcherBuilder;
    #[link_name = "_ZNK6icu_7813LocaleMatcher7Builder5buildER10UErrorCode"]
    pub fn build_const(p0: *mut LocaleMatcher, p1: *const LocaleMatcherBuilder, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7813LocaleMatcherD1Ev"]
    pub fn destroy_9(p0: *mut LocaleMatcher);
    #[link_name = "_ZNK6icu_7813LocaleMatcher18getBestMatchResultERKNS_6LocaleER10UErrorCode"]
    pub fn get_best_match_result(
        p0: *mut LocaleMatcherResult,
        p1: *const LocaleMatcher,
        p2: *const Locale,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7813LocaleMatcher18getBestMatchResultERNS_6Locale8IteratorER10UErrorCode"]
    pub fn get_best_match_result_locale_iterator(
        p0: *mut LocaleMatcherResult,
        p1: *const LocaleMatcher,
        p2: *mut LocaleIterator,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7818LocaleDisplayNames14createInstanceERKNS_6LocaleEP15UDisplayContexti"]
    pub fn create_instance_u_display_context(
        p0: *const Locale,
        p1: *mut UDisplayContext,
        p2: i32,
    ) -> *mut LocaleDisplayNames;
    #[link_name = "_ZN6icu_786Locale8IteratorD1Ev"]
    pub fn destroy_11(p0: *mut LocaleIterator);
    #[link_name = "_ZN6icu_786LocaleC1Ev"]
    pub fn construct_3(p0: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleC1EPKcS2_S2_S2_"]
    pub fn construct_with_language(p0: *mut Locale, p1: *const i8, p2: *const i8, p3: *const i8, p4: *const i8);
    #[link_name = "_ZN6icu_786LocaleC1ERKS0_"]
    pub fn construct_copy(p0: *mut Locale, p1: *const Locale);
    #[link_name = "_ZN6icu_786LocaleC1EOS0_"]
    pub fn construct_move(p0: *mut Locale, p1: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleD1Ev"]
    pub fn destroy_10(p0: *mut Locale);
    #[link_name = "_ZN6icu_786LocaleaSERKS0_"]
    pub fn assign(p0: *mut Locale, p1: *const Locale) -> *mut Locale;
    #[link_name = "_ZN6icu_786LocaleaSEOS0_"]
    pub fn assign_move(p0: *mut Locale, p1: *mut Locale) -> *mut Locale;
    #[link_name = "_ZNK6icu_786LocaleeqERKS0_"]
    pub fn eq(p0: *const Locale, p1: *const Locale) -> bool;
    #[link_name = "_ZNK6icu_786Locale5cloneEv"]
    pub fn clone_const(p0: *const Locale) -> *mut Locale;
    #[link_name = "_ZN6icu_786Locale10setDefaultERKS0_R10UErrorCode"]
    pub fn set_default(p0: *const Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale14forLanguageTagENS_11StringPieceER10UErrorCode"]
    pub fn for_language_tag(p0: *mut Locale, p1: StringPiece, p2: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale13toLanguageTagERNS_8ByteSinkER10UErrorCode"]
    pub fn to_language_tag(p0: *const Locale, p1: *mut ByteSink, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale14createFromNameEPKc"]
    pub fn create_from_name(p0: *mut Locale, p1: *const i8);
    #[link_name = "_ZN6icu_786Locale15createCanonicalEPKc"]
    pub fn create_canonical(p0: *mut Locale, p1: *const i8);
    #[link_name = "_ZNK6icu_786Locale11getLanguageEv"]
    pub fn get_language(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale9getScriptEv"]
    pub fn get_script(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale10getCountryEv"]
    pub fn get_country(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale10getVariantEv"]
    pub fn get_variant(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale7getNameEv"]
    pub fn get_name(p0: *const Locale) -> *const i8;
    #[link_name = "_ZNK6icu_786Locale11getBaseNameEv"]
    pub fn get_base_name(p0: *const Locale) -> *const i8;
    #[link_name = "_ZN6icu_786Locale16addLikelySubtagsER10UErrorCode"]
    pub fn add_likely_subtags(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale15minimizeSubtagsER10UErrorCode"]
    pub fn minimize_subtags(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale12canonicalizeER10UErrorCode"]
    pub fn canonicalize(p0: *mut Locale, p1: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale14createKeywordsER10UErrorCode"]
    pub fn create_keywords(p0: *const Locale, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZNK6icu_786Locale15getKeywordValueEPKcPciR10UErrorCode"]
    pub fn get_keyword_value(p0: *const Locale, p1: *const i8, p2: *mut i8, p3: i32, p4: *mut UErrorCode) -> i32;
    #[link_name = "_ZNK6icu_786Locale22getUnicodeKeywordValueENS_11StringPieceERNS_8ByteSinkER10UErrorCode"]
    pub fn get_unicode_keyword_value(p0: *const Locale, p1: StringPiece, p2: *mut ByteSink, p3: *mut UErrorCode);
    #[link_name = "_ZN6icu_786Locale22setUnicodeKeywordValueENS_11StringPieceES1_R10UErrorCode"]
    pub fn set_unicode_keyword_value(p0: *mut Locale, p1: StringPiece, p2: StringPiece, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786Locale13isRightToLeftEv"]
    pub fn is_right_to_left(p0: *const Locale) -> i8;
    #[link_name = "_ZN6icu_7811Normalizer211getInstanceEPKcS2_19UNormalization2ModeR10UErrorCode"]
    pub fn get_instance(
        p0: *const i8,
        p1: *const i8,
        p2: UNormalization2Mode,
        p3: *mut UErrorCode,
    ) -> *const Normalizer2;
    #[link_name = "_ZN6icu_7811StringPieceC1EPKc"]
    pub fn construct_from_str(p0: *mut StringPiece, p1: *const i8);
    #[link_name = "u_hasBinaryProperty_78"]
    pub fn u_has_binary_property_78(p0: i32, p1: UProperty) -> i8;
    pub fn u_isupper_78(p0: i32) -> i8;
    pub fn u_isalpha_78(p0: i32) -> i8;
    #[link_name = "u_charType_78"]
    pub fn u_char_type_78(p0: i32) -> i8;
    #[link_name = "u_getPropertyName_78"]
    pub fn u_get_property_name_78(p0: UProperty, p1: UPropertyNameChoice) -> *const i8;
    #[link_name = "u_getPropertyEnum_78"]
    pub fn u_get_property_enum_78(p0: *const i8) -> UProperty;
    #[link_name = "u_getPropertyValueName_78"]
    pub fn u_get_property_value_name_78(p0: UProperty, p1: i32, p2: UPropertyNameChoice) -> *const i8;
    #[link_name = "u_getPropertyValueEnum_78"]
    pub fn u_get_property_value_enum_78(p0: UProperty, p1: *const i8) -> i32;
    #[link_name = "u_foldCase_78"]
    pub fn u_fold_case_78(p0: i32, p1: u32) -> i32;
    #[link_name = "ucurr_getName_78"]
    pub fn ucurr_get_name_78(
        p0: *const u16,
        p1: *const i8,
        p2: UCurrNameStyle,
        p3: *mut i8,
        p4: *mut i32,
        p5: *mut UErrorCode,
    ) -> *const u16;
    #[link_name = "ucurr_getDefaultFractionDigits_78"]
    pub fn ucurr_get_default_fraction_digits_78(p0: *const u16, p1: *mut UErrorCode) -> i32;
    #[link_name = "ucurr_openISOCurrencies_78"]
    pub fn ucurr_open_iso_currencies_78(p0: u32, p1: *mut UErrorCode) -> *mut UEnumeration;
    pub fn udata_open_78(p0: *const i8, p1: *const i8, p2: *const i8, p3: *mut UErrorCode) -> *mut UDataMemory;
    pub fn udata_close_78(p0: *mut UDataMemory);
    #[link_name = "udata_getMemory_78"]
    pub fn udata_get_memory_78(p0: *mut UDataMemory) -> *const rt::c_void;
    #[link_name = "udata_setCommonData_78"]
    pub fn udata_set_common_data_78(p0: *const rt::c_void, p1: *mut UErrorCode);
    #[link_name = "udata_setFileAccess_78"]
    pub fn udata_set_file_access_78(p0: UDataFileAccess, p1: *mut UErrorCode);
    pub fn uenum_close_78(p0: *mut UEnumeration);
    pub fn uenum_next_78(p0: *mut UEnumeration, p1: *mut i32, p2: *mut UErrorCode) -> *const i8;
    #[link_name = "uloc_openAvailableByType_78"]
    pub fn uloc_open_available_by_type_78(p0: ULocAvailableType, p1: *mut UErrorCode) -> *mut UEnumeration;
    #[link_name = "uloc_toUnicodeLocaleKey_78"]
    pub fn uloc_to_unicode_locale_key_78(p0: *const i8) -> *const i8;
    #[link_name = "uloc_toUnicodeLocaleType_78"]
    pub fn uloc_to_unicode_locale_type_78(p0: *const i8, p1: *const i8) -> *const i8;
    #[link_name = "uloc_toLegacyKey_78"]
    pub fn uloc_to_legacy_key_78(p0: *const i8) -> *const i8;
    #[link_name = "uloc_toLegacyType_78"]
    pub fn uloc_to_legacy_type_78(p0: *const i8, p1: *const i8) -> *const i8;
    #[link_name = "_ZN6icu_7810UnicodeSetC1Eii"]
    pub fn construct_with_start(p0: *mut UnicodeSet, p1: i32, p2: i32);
    #[link_name = "_ZN6icu_7810UnicodeSetC1ERKS0_"]
    pub fn construct_copy_unicode_set(p0: *mut UnicodeSet, p1: *const UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSet6freezeEv"]
    pub fn freeze(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet21applyIntPropertyValueE9UPropertyiR10UErrorCode"]
    pub fn apply_int_property_value(
        p0: *mut UnicodeSet,
        p1: UProperty,
        p2: i32,
        p3: *mut UErrorCode,
    ) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet4sizeEv"]
    pub fn size(p0: *const UnicodeSet) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet7isEmptyEv"]
    pub fn is_empty(p0: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet10hasStringsEv"]
    pub fn has_strings(p0: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet8containsEi"]
    pub fn contains(p0: *const UnicodeSet, p1: i32) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet11containsAllERKS0_"]
    pub fn contains_all(p0: *const UnicodeSet, p1: *const UnicodeSet) -> i8;
    #[link_name = "_ZNK6icu_7810UnicodeSet12containsNoneERKS0_"]
    pub fn contains_none(p0: *const UnicodeSet, p1: *const UnicodeSet) -> i8;
    #[link_name = "_ZN6icu_7810UnicodeSet3addEii"]
    pub fn add_with_end(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet10complementEv"]
    pub fn complement(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet6addAllERKS0_"]
    pub fn add_all(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9retainAllERKS0_"]
    pub fn retain_all(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet16removeAllStringsEv"]
    pub fn remove_all_strings(p0: *mut UnicodeSet) -> *mut UnicodeSet;
    pub fn u_strlen_78(p0: *const u16) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString7indexOfEPKDsiiii"]
    pub fn index_of(p0: *const UnicodeString, p1: *const u16, p2: i32, p3: i32, p4: i32, p5: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString14getChar32StartEi"]
    pub fn get_char32_start(p0: *const UnicodeString, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString13tempSubStringEii"]
    pub fn temp_sub_string(p0: *mut UnicodeString, p1: *const UnicodeString, p2: i32, p3: i32);
    #[link_name = "_ZNK6icu_7813UnicodeString6toUTF8ERNS_8ByteSinkE"]
    pub fn to_utf8(p0: *const UnicodeString, p1: *mut ByteSink);
    #[link_name = "_ZN6icu_7813UnicodeStringaSERKS0_"]
    pub fn assign_unicode_string(p0: *mut UnicodeString, p1: *const UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeStringaSEOS0_"]
    pub fn assign_move_unicode_string(p0: *mut UnicodeString, p1: *mut UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString5setToEaNS_14ConstChar16PtrEi"]
    pub fn set_to(p0: *mut UnicodeString, p1: i8, p2: *mut ConstChar16Ptr, p3: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString10setToBogusEv"]
    pub fn set_to_bogus(p0: *mut UnicodeString);
    #[link_name = "_ZN6icu_7813UnicodeString6appendEi"]
    pub fn append_i32(p0: *mut UnicodeString, p1: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString14findAndReplaceEiiRKS0_iiS2_ii"]
    pub fn find_and_replace(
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
    pub fn get_terminated_buffer(p0: *mut UnicodeString) -> *const u16;
    #[link_name = "_ZN6icu_7813UnicodeStringC1EDs"]
    pub fn construct_from_u16(p0: *mut UnicodeString, p1: u16);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKDsi"]
    pub fn construct_with_text(p0: *mut UnicodeString, p1: *const u16, p2: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EaNS_14ConstChar16PtrEi"]
    pub fn construct_with_is_terminated(p0: *mut UnicodeString, p1: i8, p2: *mut ConstChar16Ptr, p3: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKciNS0_10EInvariantE"]
    pub fn construct_with_src(p0: *mut UnicodeString, p1: *const i8, p2: i32, p3: EInvariant);
    #[link_name = "_ZN6icu_7813UnicodeStringC1ERKS0_"]
    pub fn construct_copy_unicode_string(p0: *mut UnicodeString, p1: *const UnicodeString);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EOS0_"]
    pub fn construct_move_unicode_string(p0: *mut UnicodeString, p1: *mut UnicodeString);
    #[link_name = "_ZNK6icu_7813UnicodeString5cloneEv"]
    pub fn clone_const_2(p0: *const UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_7813UnicodeString8doEqualsEPKDsi"]
    pub fn do_equals(p0: *const UnicodeString, p1: *const u16, p2: i32) -> i8;
    #[link_name = "_ZNK6icu_7813UnicodeString17doEqualsSubstringEiiPKDsii"]
    pub fn do_equals_substring(p0: *const UnicodeString, p1: i32, p2: i32, p3: *const u16, p4: i32, p5: i32) -> i8;
    #[link_name = "_ZNK6icu_7813UnicodeString9doIndexOfEDsii"]
    pub fn do_index_of(p0: *const UnicodeString, p1: u16, p2: i32, p3: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString9doIndexOfEiii"]
    pub fn do_index_of_i32(p0: *const UnicodeString, p1: i32, p2: i32, p3: i32) -> i32;
    #[link_name = "_ZN6icu_7813UnicodeString9doReplaceEiiPKDsii"]
    pub fn do_replace_u16(
        p0: *mut UnicodeString,
        p1: i32,
        p2: i32,
        p3: *const u16,
        p4: i32,
        p5: i32,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString9doReplaceEiiNSt4__Cr17basic_string_viewIDsNS1_11char_traitsIDsEEEE"]
    pub fn do_replace(
        p0: *mut UnicodeString,
        p1: i32,
        p2: i32,
        p3: basic_string_view<u16, CharTraitsU16>,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendERKS0_ii"]
    pub fn do_append_unicode_string(
        p0: *mut UnicodeString,
        p1: *const UnicodeString,
        p2: i32,
        p3: i32,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendEPKDsii"]
    pub fn do_append_u16(p0: *mut UnicodeString, p1: *const u16, p2: i32, p3: i32) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString8doAppendENSt4__Cr17basic_string_viewIDsNS1_11char_traitsIDsEEEE"]
    pub fn do_append(p0: *mut UnicodeString, p1: basic_string_view<u16, CharTraitsU16>) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeString7unBogusEv"]
    pub fn un_bogus(p0: *mut UnicodeString);
    #[link_name = "_ZN6icu_787UMemorynwEm"]
    pub fn operator_new(p0: usize) -> *mut rt::c_void;
    #[link_name = "_ZN6icu_787UMemorydlEPv"]
    pub fn operator_delete(p0: *mut rt::c_void);
    pub fn ures_open_78(p0: *const i8, p1: *const i8, p2: *mut UErrorCode) -> *mut UResourceBundle;
    pub fn ures_close_78(p0: *mut UResourceBundle);
    #[link_name = "ures_getByKey_78"]
    pub fn ures_get_by_key_78(
        p0: *const UResourceBundle,
        p1: *const i8,
        p2: *mut UResourceBundle,
        p3: *mut UErrorCode,
    ) -> *mut UResourceBundle;
    #[link_name = "_ZN6icu_7818UnicodeSetIteratorC1ERKNS_10UnicodeSetE"]
    pub fn construct_from_unicode_set(p0: *mut UnicodeSetIterator, p1: *const UnicodeSet);
    #[link_name = "_ZN6icu_7818UnicodeSetIteratorD1Ev"]
    pub fn destroy_14(p0: *mut UnicodeSetIterator);
    #[link_name = "_ZN6icu_7818UnicodeSetIterator9getStringEv"]
    pub fn get_string(p0: *mut UnicodeSetIterator) -> *const UnicodeString;
    #[link_name = "_ZN6icu_7818UnicodeSetIterator4nextEv"]
    pub fn next(p0: *mut UnicodeSetIterator) -> i8;
    pub fn u_strcmp_78(p0: *const u16, p1: *const u16) -> i32;
    #[link_name = "u_strToUpper_78"]
    pub fn u_str_to_upper_78(p0: *mut u16, p1: i32, p2: *const u16, p3: i32, p4: *const i8, p5: *mut UErrorCode)
    -> i32;
    #[link_name = "u_strToLower_78"]
    pub fn u_str_to_lower_78(p0: *mut u16, p1: i32, p2: *const u16, p3: i32, p4: *const i8, p5: *mut UErrorCode)
    -> i32;
    #[link_name = "_ZN6icu_788Calendar14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance(p0: *const Locale, p1: *mut UErrorCode) -> *mut Calendar;
    #[link_name = "_ZN6icu_788Calendar14createInstanceEPNS_8TimeZoneERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_time_zone(p0: *mut TimeZone, p1: *const Locale, p2: *mut UErrorCode) -> *mut Calendar;
    #[link_name = "_ZN6icu_788Calendar25getKeywordValuesForLocaleEPKcRKNS_6LocaleEaR10UErrorCode"]
    pub fn get_keyword_values_for_locale(
        p0: *const i8,
        p1: *const Locale,
        p2: i8,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788Calendar11setTimeZoneERKNS_8TimeZoneE"]
    pub fn set_time_zone(p0: *mut Calendar, p1: *const TimeZone);
    #[link_name = "_ZNK6icu_788Calendar11getTimeZoneEv"]
    pub fn get_time_zone(p0: *const Calendar) -> *const TimeZone;
    #[link_name = "_ZNK6icu_788Calendar17getFirstDayOfWeekEv"]
    pub fn get_first_day_of_week(p0: *const Calendar) -> EDaysOfWeek;
    #[link_name = "_ZN6icu_788Calendar15setTimeInMillisEdR10UErrorCode"]
    pub fn set_time_in_millis(p0: *mut Calendar, p1: f64, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_788Collator14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_2(p0: *const Locale, p1: *mut UErrorCode) -> *mut Collator;
    #[link_name = "_ZN6icu_788Collator19getAvailableLocalesERi"]
    pub fn get_available_locales(p0: *mut i32) -> *const Locale;
    #[link_name = "_ZN6icu_788Collator16getKeywordValuesEPKcR10UErrorCode"]
    pub fn get_keyword_values(p0: *const i8, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788Collator25getKeywordValuesForLocaleEPKcRKNS_6LocaleEaR10UErrorCode"]
    pub fn get_keyword_values_for_locale_2(
        p0: *const i8,
        p1: *const Locale,
        p2: i8,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7812CurrencyUnitC1ENS_14ConstChar16PtrER10UErrorCode"]
    pub fn construct_with_iso_code(p0: *mut CurrencyUnit, p1: *mut ConstChar16Ptr, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7812CurrencyUnitD1Ev"]
    pub fn destroy_15(p0: *mut CurrencyUnit);
    #[link_name = "_ZNK6icu_7810DateFormat6formatEdRNS_13UnicodeStringEPNS_21FieldPositionIteratorER10UErrorCode"]
    pub fn format_with_pos_iter(
        p0: *const DateFormat,
        p1: f64,
        p2: *mut UnicodeString,
        p3: *mut FieldPositionIterator,
        p4: *mut UErrorCode,
    ) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_7810DateFormat6formatEdRNS_13UnicodeStringE"]
    pub fn format(p0: *const DateFormat, p1: f64, p2: *mut UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7810DateFormat18createTimeInstanceENS0_6EStyleERKNS_6LocaleE"]
    pub fn create_time_instance(p0: EStyle, p1: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat18createDateInstanceENS0_6EStyleERKNS_6LocaleE"]
    pub fn create_date_instance(p0: EStyle, p1: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat22createDateTimeInstanceENS0_6EStyleES1_RKNS_6LocaleE"]
    pub fn create_date_time_instance(p0: EStyle, p1: EStyle, p2: *const Locale) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7810DateFormat25createInstanceForSkeletonERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_for_skeleton(
        p0: *const UnicodeString,
        p1: *const Locale,
        p2: *mut UErrorCode,
    ) -> *mut DateFormat;
    #[link_name = "_ZN6icu_7813DecimalFormat24setMinimumGroupingDigitsEi"]
    pub fn set_minimum_grouping_digits(p0: *mut DecimalFormat, p1: i32);
    #[link_name = "_ZN6icu_7813DecimalFormat16getStaticClassIDEv"]
    pub fn get_static_class_id() -> *mut rt::c_void;
    #[link_name = "_ZN6icu_7817DateFormatSymbolsC1ERKNS_6LocaleER10UErrorCode"]
    pub fn construct_with_locale(p0: *mut DateFormatSymbols, p1: *const Locale, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7817DateFormatSymbolsD1Ev"]
    pub fn destroy_16(p0: *mut DateFormatSymbols);
    #[link_name = "_ZNK6icu_7817DateFormatSymbols22getTimeSeparatorStringERNS_13UnicodeStringE"]
    pub fn get_time_separator_string(p0: *const DateFormatSymbols, p1: *mut UnicodeString) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7821FormattedDateIntervalD1Ev"]
    pub fn destroy_17(p0: *mut FormattedDateInterval);
    #[link_name = "_ZN6icu_7818DateIntervalFormat14createInstanceERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_unicode_string(
        p0: *const UnicodeString,
        p1: *const Locale,
        p2: *mut UErrorCode,
    ) -> *mut DateIntervalFormat;
    #[link_name = "_ZNK6icu_7818DateIntervalFormat13formatToValueERNS_8CalendarES2_R10UErrorCode"]
    pub fn format_to_value(
        p0: *mut FormattedDateInterval,
        p1: *const DateIntervalFormat,
        p2: *mut Calendar,
        p3: *mut Calendar,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_3(p0: *const Locale, p1: *mut UErrorCode) -> *mut DateTimePatternGenerator;
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator5cloneEv"]
    pub fn clone_const_3(p0: *const DateTimePatternGenerator) -> *mut DateTimePatternGenerator;
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator17staticGetSkeletonERKNS_13UnicodeStringER10UErrorCode"]
    pub fn static_get_skeleton(p0: *mut UnicodeString, p1: *const UnicodeString, p2: *mut UErrorCode);
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator19getFieldDisplayNameE21UDateTimePatternField23UDateTimePGDisplayWidth"]
    pub fn get_field_display_name(
        p0: *mut UnicodeString,
        p1: *const DateTimePatternGenerator,
        p2: UDateTimePatternField,
        p3: UDateTimePGDisplayWidth,
    );
    #[link_name = "_ZN6icu_7824DateTimePatternGenerator14getBestPatternERKNS_13UnicodeStringE28UDateTimePatternMatchOptionsR10UErrorCode"]
    pub fn get_best_pattern(
        p0: *mut UnicodeString,
        p1: *mut DateTimePatternGenerator,
        p2: *const UnicodeString,
        p3: UDateTimePatternMatchOptions,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7824DateTimePatternGenerator19getDefaultHourCycleER10UErrorCode"]
    pub fn get_default_hour_cycle(p0: *const DateTimePatternGenerator, p1: *mut UErrorCode) -> UDateFormatHourCycle;
    #[link_name = "_ZN6icu_7813FieldPositionD1Ev"]
    pub fn destroy_18(p0: *mut FieldPosition);
    #[link_name = "_ZN6icu_7811FormattableC1Ev"]
    pub fn construct_5(p0: *mut Formattable);
    #[link_name = "_ZN6icu_7811FormattableC1Ed"]
    pub fn construct_from_f64(p0: *mut Formattable, p1: f64);
    #[link_name = "_ZN6icu_7811FormattableC1ENS_11StringPieceER10UErrorCode"]
    pub fn construct_with_number(p0: *mut Formattable, p1: StringPiece, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7811FormattableC1ERKS0_"]
    pub fn construct_copy_formattable(p0: *mut Formattable, p1: *const Formattable);
    #[link_name = "_ZN6icu_7811FormattableaSERKS0_"]
    pub fn assign_formattable(p0: *mut Formattable, p1: *const Formattable) -> *mut Formattable;
    #[link_name = "_ZN6icu_7811FormattableD1Ev"]
    pub fn destroy_19(p0: *mut Formattable);
    #[link_name = "_ZN6icu_786number15FormattedNumberC1EOS1_"]
    pub fn construct_move_formatted_number(p0: *mut FormattedNumber, p1: *mut FormattedNumber);
    #[link_name = "_ZN6icu_786number15FormattedNumberD1Ev"]
    pub fn destroy_20(p0: *mut FormattedNumber);
    #[link_name = "_ZN6icu_786number15FormattedNumberaSEOS1_"]
    pub fn assign_move_formatted_number(p0: *mut FormattedNumber, p1: *mut FormattedNumber) -> *mut FormattedNumber;
    #[link_name = "_ZN6icu_7824ConstrainedFieldPositionC1Ev"]
    pub fn construct_6(p0: *mut ConstrainedFieldPosition);
    #[link_name = "_ZN6icu_7824ConstrainedFieldPositionD1Ev"]
    pub fn destroy_21(p0: *mut ConstrainedFieldPosition);
    #[link_name = "_ZN6icu_7824ConstrainedFieldPosition17constrainCategoryEi"]
    pub fn constrain_category(p0: *mut ConstrainedFieldPosition, p1: i32);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorD1Ev"]
    pub fn destroy_22(p0: *mut FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorC1Ev"]
    pub fn construct_7(p0: *mut FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIteratorC1ERKS0_"]
    pub fn construct_copy_field_position_iterator(p0: *mut FieldPositionIterator, p1: *const FieldPositionIterator);
    #[link_name = "_ZN6icu_7821FieldPositionIterator4nextERNS_13FieldPositionE"]
    pub fn next_with_fp(p0: *mut FieldPositionIterator, p1: *mut FieldPosition) -> i8;
    #[link_name = "_ZN6icu_7817GregorianCalendar18setGregorianChangeEdR10UErrorCode"]
    pub fn set_gregorian_change(p0: *mut GregorianCalendar, p1: f64, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7817GregorianCalendar16getStaticClassIDEv"]
    pub fn get_static_class_id_2() -> *mut rt::c_void;
    #[link_name = "_ZN6icu_7813FormattedListD1Ev"]
    pub fn destroy_23(p0: *mut FormattedList);
    #[link_name = "_ZN6icu_7813ListFormatter14createInstanceERKNS_6LocaleE18UListFormatterType19UListFormatterWidthR10UErrorCode"]
    pub fn create_instance_u_list_formatter_type(
        p0: *const Locale,
        p1: UListFormatterType,
        p2: UListFormatterWidth,
        p3: *mut UErrorCode,
    ) -> *mut ListFormatter;
    #[link_name = "_ZNK6icu_7813ListFormatter20formatStringsToValueEPKNS_13UnicodeStringEiR10UErrorCode"]
    pub fn format_strings_to_value(
        p0: *mut FormattedList,
        p1: *const ListFormatter,
        p2: *const UnicodeString,
        p3: i32,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_7811MeasureUnitC1Ev"]
    pub fn construct_8(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnitC1ERKS0_"]
    pub fn construct_copy_measure_unit(p0: *mut MeasureUnit, p1: *const MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnitaSERKS0_"]
    pub fn assign_measure_unit(p0: *mut MeasureUnit, p1: *const MeasureUnit) -> *mut MeasureUnit;
    #[link_name = "_ZN6icu_7811MeasureUnitaSEOS0_"]
    pub fn assign_move_measure_unit(p0: *mut MeasureUnit, p1: *mut MeasureUnit) -> *mut MeasureUnit;
    #[link_name = "_ZN6icu_7811MeasureUnitD1Ev"]
    pub fn destroy_24(p0: *mut MeasureUnit);
    #[link_name = "_ZNK6icu_7811MeasureUniteqERKNS_7UObjectE"]
    pub fn eq_u_object(p0: *const MeasureUnit, p1: *const UObject) -> bool;
    #[link_name = "_ZNK6icu_7811MeasureUnit7getTypeEv"]
    pub fn get_type(p0: *const MeasureUnit) -> *const i8;
    #[link_name = "_ZNK6icu_7811MeasureUnit10getSubtypeEv"]
    pub fn get_subtype(p0: *const MeasureUnit) -> *const i8;
    #[link_name = "_ZN6icu_7811MeasureUnit12getAvailableEPS0_iR10UErrorCode"]
    pub fn get_available(p0: *mut MeasureUnit, p1: i32, p2: *mut UErrorCode) -> i32;
    #[link_name = "_ZN6icu_7811MeasureUnit10getPercentEv"]
    pub fn get_percent(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit6getDayEv"]
    pub fn get_day(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getHourEv"]
    pub fn get_hour(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit14getMicrosecondEv"]
    pub fn get_microsecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit14getMillisecondEv"]
    pub fn get_millisecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit9getMinuteEv"]
    pub fn get_minute(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit8getMonthEv"]
    pub fn get_month(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit13getNanosecondEv"]
    pub fn get_nanosecond(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit9getSecondEv"]
    pub fn get_second(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getWeekEv"]
    pub fn get_week(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_7811MeasureUnit7getYearEv"]
    pub fn get_year(p0: *mut MeasureUnit);
    #[link_name = "_ZN6icu_786number8Notation10scientificEv"]
    pub fn scientific() -> ScientificNotation;
    #[link_name = "_ZN6icu_786number8Notation11engineeringEv"]
    pub fn engineering() -> ScientificNotation;
    #[link_name = "_ZN6icu_786number8Notation12compactShortEv"]
    pub fn compact_short() -> Notation;
    #[link_name = "_ZN6icu_786number8Notation11compactLongEv"]
    pub fn compact_long() -> Notation;
    #[link_name = "_ZN6icu_786number8Notation6simpleEv"]
    pub fn simple() -> Notation;
    #[link_name = "_ZN6icu_786number9Precision9unlimitedEv"]
    pub fn unlimited() -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision14minMaxFractionEii"]
    pub fn min_max_fraction(p0: i32, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision23minMaxSignificantDigitsEii"]
    pub fn min_max_significant_digits(p0: i32, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number9Precision14incrementExactEms"]
    pub fn increment_exact(p0: usize, p1: i16) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number9Precision19trailingZeroDisplayE26UNumberTrailingZeroDisplay"]
    pub fn trailing_zero_display(p0: *const Precision, p1: UNumberTrailingZeroDisplay) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number17FractionPrecision21withSignificantDigitsEii23UNumberRoundingPriority"]
    pub fn with_significant_digits(
        p0: *const FractionPrecision,
        p1: i32,
        p2: i32,
        p3: UNumberRoundingPriority,
    ) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZNK6icu_786number18IncrementPrecision15withMinFractionEi"]
    pub fn with_min_fraction(p0: *const IncrementPrecision, p1: i32) -> rt::InMemory<[u64; 4]>;
    #[link_name = "_ZN6icu_786number12IntegerWidth10zeroFillToEi"]
    pub fn zero_fill_to(p0: i32) -> rt::Words<u64, u64>;
    #[link_name = "_ZN6icu_786number5Scale10powerOfTenEi"]
    pub fn power_of_ten(p0: *mut Scale, p1: i32);
    #[link_name = "_ZN6icu_786number5ScaleD1Ev"]
    pub fn destroy_25(p0: *mut Scale);
    #[link_name = "_ZN6icu_786number4impl10StringPropD1Ev"]
    pub fn destroy_26(p0: *mut StringProp);
    #[link_name = "_ZN6icu_786number4impl14SymbolsWrapperD1Ev"]
    pub fn destroy_27(p0: *mut SymbolsWrapper);
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE8notationERKNS0_8NotationE"]
    pub fn notation(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Notation,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE4unitERKNS_11MeasureUnitE"]
    pub fn unit(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE4unitERKNS_11MeasureUnitE"]
    pub fn unit_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE7perUnitERKNS_11MeasureUnitE"]
    pub fn per_unit(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const MeasureUnit,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE9precisionERKNS0_9PrecisionE"]
    pub fn precision(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const Precision,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE9precisionERKNS0_9PrecisionE"]
    pub fn precision_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Precision,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn rounding_mode(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn rounding_mode_mut(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12roundingModeE25UNumberFormatRoundingMode"]
    pub fn rounding_mode_mut_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberFormatRoundingMode,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn grouping(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn grouping_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE8groupingE23UNumberGroupingStrategy"]
    pub fn grouping_mut(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberGroupingStrategy,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12integerWidthERKNS0_12IntegerWidthE"]
    pub fn integer_width(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const IntegerWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12integerWidthERKNS0_12IntegerWidthE"]
    pub fn integer_width_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const IntegerWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE12adoptSymbolsEPNS_15NumberingSystemE"]
    pub fn adopt_symbols(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *mut NumberingSystem,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE12adoptSymbolsEPNS_15NumberingSystemE"]
    pub fn adopt_symbols_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *mut NumberingSystem,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE9unitWidthE16UNumberUnitWidth"]
    pub fn unit_width(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberUnitWidth,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE9unitWidthE16UNumberUnitWidth"]
    pub fn unit_width_mut(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberUnitWidth,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE4signE18UNumberSignDisplay"]
    pub fn sign(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: UNumberSignDisplay,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE4signE18UNumberSignDisplay"]
    pub fn sign_2(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: UNumberSignDisplay,
    );
    #[link_name = "_ZNKR6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE5scaleERKNS0_5ScaleE"]
    pub fn scale(
        p0: *mut LocalizedNumberFormatter,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *const Scale,
    );
    #[link_name = "_ZNO6icu_786number23NumberFormatterSettingsINS0_26UnlocalizedNumberFormatterEE5scaleERKNS0_5ScaleE"]
    pub fn scale_mut(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut NumberFormatterSettings<UnlocalizedNumberFormatter>,
        p2: *const Scale,
    );
    #[link_name = "_ZNK6icu_786number23NumberFormatterSettingsINS0_24LocalizedNumberFormatterEE10toSkeletonER10UErrorCode"]
    pub fn to_skeleton(
        p0: *mut UnicodeString,
        p1: *const NumberFormatterSettings<LocalizedNumberFormatter>,
        p2: *mut UErrorCode,
    );
    #[link_name = "_ZNKR6icu_786number26UnlocalizedNumberFormatter6localeERKNS_6LocaleE"]
    pub fn locale(p0: *mut LocalizedNumberFormatter, p1: *const UnlocalizedNumberFormatter, p2: *const Locale);
    #[link_name = "_ZNO6icu_786number26UnlocalizedNumberFormatter6localeERKNS_6LocaleE"]
    pub fn locale_mut(p0: *mut LocalizedNumberFormatter, p1: *mut UnlocalizedNumberFormatter, p2: *const Locale);
    #[link_name = "_ZN6icu_786number26UnlocalizedNumberFormatteraSEOS1_"]
    pub fn assign_move_unlocalized_number_formatter(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *mut UnlocalizedNumberFormatter,
    ) -> *mut UnlocalizedNumberFormatter;
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter9formatIntElR10UErrorCode"]
    pub fn format_int(p0: *mut FormattedNumber, p1: *const LocalizedNumberFormatter, p2: isize, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter12formatDoubleEdR10UErrorCode"]
    pub fn format_double(p0: *mut FormattedNumber, p1: *const LocalizedNumberFormatter, p2: f64, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_786number24LocalizedNumberFormatter13formatDecimalENS_11StringPieceER10UErrorCode"]
    pub fn format_decimal(
        p0: *mut FormattedNumber,
        p1: *const LocalizedNumberFormatter,
        p2: StringPiece,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterC1ERKS1_"]
    pub fn construct_copy_localized_number_formatter(
        p0: *mut LocalizedNumberFormatter,
        p1: *const LocalizedNumberFormatter,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterC1EOS1_"]
    pub fn construct_move_localized_number_formatter(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut LocalizedNumberFormatter,
    );
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatteraSEOS1_"]
    pub fn assign_move_localized_number_formatter(
        p0: *mut LocalizedNumberFormatter,
        p1: *mut LocalizedNumberFormatter,
    ) -> *mut LocalizedNumberFormatter;
    #[link_name = "_ZN6icu_786number24LocalizedNumberFormatterD1Ev"]
    pub fn destroy_28(p0: *mut LocalizedNumberFormatter);
    #[link_name = "_ZN6icu_786number15NumberFormatter11forSkeletonERKNS_13UnicodeStringER11UParseErrorR10UErrorCode"]
    pub fn for_skeleton(
        p0: *mut UnlocalizedNumberFormatter,
        p1: *const UnicodeString,
        p2: *mut UParseError,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNO6icu_786number28NumberRangeFormatterSettingsINS0_31UnlocalizedNumberRangeFormatterEE19numberFormatterBothEONS0_26UnlocalizedNumberFormatterE"]
    pub fn number_formatter_both(
        p0: *mut UnlocalizedNumberRangeFormatter,
        p1: *mut NumberRangeFormatterSettings<UnlocalizedNumberRangeFormatter>,
        p2: *mut UnlocalizedNumberFormatter,
    );
    #[link_name = "_ZNO6icu_786number31UnlocalizedNumberRangeFormatter6localeERKNS_6LocaleE"]
    pub fn locale_mut_2(
        p0: *mut LocalizedNumberRangeFormatter,
        p1: *mut UnlocalizedNumberRangeFormatter,
        p2: *const Locale,
    );
    #[link_name = "_ZNK6icu_786number29LocalizedNumberRangeFormatter22formatFormattableRangeERKNS_11FormattableES4_R10UErrorCode"]
    pub fn format_formattable_range(
        p0: *mut FormattedNumberRange,
        p1: *const LocalizedNumberRangeFormatter,
        p2: *const Formattable,
        p3: *const Formattable,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZN6icu_786number29LocalizedNumberRangeFormatterC1ERKS1_"]
    pub fn construct_copy_localized_number_range_formatter(
        p0: *mut LocalizedNumberRangeFormatter,
        p1: *const LocalizedNumberRangeFormatter,
    );
    #[link_name = "_ZN6icu_786number29LocalizedNumberRangeFormatterD1Ev"]
    pub fn destroy_29(p0: *mut LocalizedNumberRangeFormatter);
    #[link_name = "_ZN6icu_786number20FormattedNumberRangeC1EOS1_"]
    pub fn construct_move_formatted_number_range(p0: *mut FormattedNumberRange, p1: *mut FormattedNumberRange);
    #[link_name = "_ZN6icu_786number20FormattedNumberRangeD1Ev"]
    pub fn destroy_30(p0: *mut FormattedNumberRange);
    #[link_name = "_ZN6icu_7812NumberFormat14createInstanceERKNS_6LocaleE18UNumberFormatStyleR10UErrorCode"]
    pub fn create_instance_u_number_format_style(
        p0: *const Locale,
        p1: UNumberFormatStyle,
        p2: *mut UErrorCode,
    ) -> *mut NumberFormat;
    #[link_name = "_ZN6icu_7815NumberingSystem14createInstanceERKNS_6LocaleER10UErrorCode"]
    pub fn create_instance_4(p0: *const Locale, p1: *mut UErrorCode) -> *mut NumberingSystem;
    #[link_name = "_ZN6icu_7815NumberingSystem17getAvailableNamesER10UErrorCode"]
    pub fn get_available_names(p0: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7815NumberingSystem20createInstanceByNameEPKcR10UErrorCode"]
    pub fn create_instance_by_name(p0: *const i8, p1: *mut UErrorCode) -> *mut NumberingSystem;
    #[link_name = "_ZNK6icu_7815NumberingSystem7getNameEv"]
    pub fn get_name_2(p0: *const NumberingSystem) -> *const i8;
    #[link_name = "_ZNK6icu_7815NumberingSystem13isAlgorithmicEv"]
    pub fn is_algorithmic(p0: *const NumberingSystem) -> i8;
    #[link_name = "_ZN6icu_7811PluralRules9forLocaleERKNS_6LocaleE11UPluralTypeR10UErrorCode"]
    pub fn for_locale(p0: *const Locale, p1: UPluralType, p2: *mut UErrorCode) -> *mut PluralRules;
    #[link_name = "_ZN6icu_7811PluralRules19getAvailableLocalesER10UErrorCode"]
    pub fn get_available_locales_u_error_code(p0: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZNK6icu_7811PluralRules6selectERKNS_6number15FormattedNumberER10UErrorCode"]
    pub fn select(p0: *mut UnicodeString, p1: *const PluralRules, p2: *const FormattedNumber, p3: *mut UErrorCode);
    #[link_name = "_ZNK6icu_7811PluralRules6selectERKNS_6number20FormattedNumberRangeER10UErrorCode"]
    pub fn select_formatted_number_range(
        p0: *mut UnicodeString,
        p1: *const PluralRules,
        p2: *const FormattedNumberRange,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7811PluralRules11getKeywordsER10UErrorCode"]
    pub fn get_keywords(p0: *const PluralRules, p1: *mut UErrorCode) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_7825FormattedRelativeDateTimeD1Ev"]
    pub fn destroy_31(p0: *mut FormattedRelativeDateTime);
    #[link_name = "_ZN6icu_7825RelativeDateTimeFormatterC1ERKNS_6LocaleEPNS_12NumberFormatE35UDateRelativeDateTimeFormatterStyle15UDisplayContextR10UErrorCode"]
    pub fn construct_with_locale_and_nf_to_adopt(
        p0: *mut RelativeDateTimeFormatter,
        p1: *const Locale,
        p2: *mut NumberFormat,
        p3: UDateRelativeDateTimeFormatterStyle,
        p4: UDisplayContext,
        p5: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter20formatNumericToValueEd21URelativeDateTimeUnitR10UErrorCode"]
    pub fn format_numeric_to_value(
        p0: *mut FormattedRelativeDateTime,
        p1: *const RelativeDateTimeFormatter,
        p2: f64,
        p3: URelativeDateTimeUnit,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter13formatToValueEd21URelativeDateTimeUnitR10UErrorCode"]
    pub fn format_to_value_f64(
        p0: *mut FormattedRelativeDateTime,
        p1: *const RelativeDateTimeFormatter,
        p2: f64,
        p3: URelativeDateTimeUnit,
        p4: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7825RelativeDateTimeFormatter14getFormatStyleEv"]
    pub fn get_format_style(p0: *const RelativeDateTimeFormatter) -> UDateRelativeDateTimeFormatterStyle;
    #[link_name = "_ZN6icu_7816SimpleDateFormatC1ERKNS_13UnicodeStringERKNS_6LocaleER10UErrorCode"]
    pub fn construct_with_pattern_and_locale(
        p0: *mut SimpleDateFormat,
        p1: *const UnicodeString,
        p2: *const Locale,
        p3: *mut UErrorCode,
    );
    #[link_name = "_ZNK6icu_7816SimpleDateFormat15getSmpFmtLocaleEv"]
    pub fn get_smp_fmt_locale(p0: *const SimpleDateFormat) -> *const Locale;
    #[link_name = "_ZN6icu_788TimeZone6getGMTEv"]
    pub fn get_gmt() -> *const TimeZone;
    #[link_name = "_ZN6icu_788TimeZone14createTimeZoneERKNS_13UnicodeStringE"]
    pub fn create_time_zone(p0: *const UnicodeString) -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone27createTimeZoneIDEnumerationE19USystemTimeZoneTypePKcPKiR10UErrorCode"]
    pub fn create_time_zone_id_enumeration(
        p0: USystemTimeZoneType,
        p1: *const i8,
        p2: *const i32,
        p3: *mut UErrorCode,
    ) -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788TimeZone17createEnumerationEv"]
    pub fn create_enumeration() -> *mut StringEnumeration;
    #[link_name = "_ZN6icu_788TimeZone18detectHostTimeZoneEv"]
    pub fn detect_host_time_zone() -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone13createDefaultEv"]
    pub fn create_default() -> *mut TimeZone;
    #[link_name = "_ZN6icu_788TimeZone12adoptDefaultEPS0_"]
    pub fn adopt_default(p0: *mut TimeZone);
    #[link_name = "_ZN6icu_788TimeZone14getCanonicalIDERKNS_13UnicodeStringERS1_R10UErrorCode"]
    pub fn get_canonical_id(
        p0: *const UnicodeString,
        p1: *mut UnicodeString,
        p2: *mut UErrorCode,
    ) -> *mut UnicodeString;
    #[link_name = "_ZNK6icu_788TimeZone14getDisplayNameEaNS0_12EDisplayTypeERNS_13UnicodeStringE"]
    pub fn get_display_name(
        p0: *const TimeZone,
        p1: i8,
        p2: EDisplayType,
        p3: *mut UnicodeString,
    ) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7818TimeZoneTransitionC1Ev"]
    pub fn construct_9(p0: *mut TimeZoneTransition);
    #[link_name = "_ZN6icu_7818TimeZoneTransitionD1Ev"]
    pub fn destroy_32(p0: *mut TimeZoneTransition);
    #[link_name = "_ZNK6icu_7818TimeZoneTransition7getTimeEv"]
    pub fn get_time(p0: *const TimeZoneTransition) -> f64;
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIddEEPdEEvT0_S5_T_"]
    pub fn __sort_f64(p0: *mut f64, p1: *mut f64, p2: *mut __less<f64>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIffEEPfEEvT0_S5_T_"]
    pub fn __sort_f32(p0: *mut f32, p1: *mut f32, p2: *mut __less<f32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIiiEEPiEEvT0_S5_T_"]
    pub fn __sort_i32(p0: *mut i32, p1: *mut i32, p2: *mut __less<i32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIllEEPlEEvT0_S5_T_"]
    pub fn __sort_isize(p0: *mut isize, p1: *mut isize, p2: *mut __less<isize>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIssEEPsEEvT0_S5_T_"]
    pub fn __sort_i16(p0: *mut i16, p1: *mut i16, p2: *mut __less<i16>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIaaEEPaEEvT0_S5_T_"]
    pub fn __sort_i8_2(p0: *mut i8, p1: *mut i8, p2: *mut __less<i8>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIhhEEPhEEvT0_S5_T_"]
    pub fn __sort_u8(p0: *mut u8, p1: *mut u8, p2: *mut __less<u8>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIjjEEPjEEvT0_S5_T_"]
    pub fn __sort_u32(p0: *mut u32, p1: *mut u32, p2: *mut __less<u32>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessImmEEPmEEvT0_S5_T_"]
    pub fn __sort_usize(p0: *mut usize, p1: *mut usize, p2: *mut __less<usize>);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIttEEPtEEvT0_S5_T_"]
    pub fn __sort_u16(p0: *mut u16, p1: *mut u16, p2: *mut __less<u16>);
    #[link_name = "_ZSt9terminatev"]
    pub fn terminate() -> !;
    #[link_name = "_ZNKSt4__Cr6locale4nameEv"]
    pub fn name_2(p0: *mut basic_string<i8>, p1: *const locale_dir::locale);
    pub fn log10(p0: f64) -> f64;
    pub fn log2(p0: f64) -> f64;
    pub fn nextafterf(p0: f32, p1: f32) -> f32;
    #[link_name = "_ZNSt4__Cr19__shared_weak_count4lockEv"]
    pub fn lock_2(p0: *mut __shared_weak_count) -> *mut __shared_weak_count;
    #[link_name = "_ZNSt4__Cr8__sp_mut4lockEv"]
    pub fn lock_3(p0: *mut __sp_mut);
    #[link_name = "_ZNSt4__Cr8__sp_mut6unlockEv"]
    pub fn unlock_2(p0: *mut __sp_mut);
    #[link_name = "_ZNSt4__Cr12__get_sp_mutEPKv"]
    pub fn __get_sp_mut(p0: *const rt::c_void) -> *mut __sp_mut;
    #[link_name = "_ZNSt4__Cr5mutex4lockEv"]
    pub fn lock_4(p0: *mut mutex);
    #[link_name = "_ZNSt4__Cr5mutex6unlockEv"]
    pub fn unlock_3(p0: *mut mutex);
    #[link_name = "_ZNSt4__Cr20__throw_system_errorEiPKc"]
    pub fn __throw_system_error(p0: i32, p1: *const i8) -> !;
    #[link_name = "_ZNSt4__Cr11this_thread9sleep_forERKNS_6chrono8durationIxNS_5ratioILl1ELl1000000000EEEEE"]
    pub fn sleep_for(p0: *const DurationI64Nano);
    #[link_name = "_ZNSt4__Cr19__thread_local_dataEv"]
    pub fn __thread_local_data() -> *mut __thread_specific_ptr;
    #[link_name = "_ZNSt4__Cr15__thread_structC1Ev"]
    pub fn construct_14(p0: *mut __thread_struct);
    #[link_name = "_ZNSt4__Cr15__thread_structD1Ev"]
    pub fn destroy_46(p0: *mut __thread_struct);
    #[link_name = "_ZNSt4__Cr6threadD1Ev"]
    pub fn destroy_47(p0: *mut thread);
    #[link_name = "_ZNSt4__Cr6thread4joinEv"]
    pub fn join(p0: *mut thread);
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
    pub fn maximal_binary_length_from_base64_u16(p0: *const u16, p1: usize) -> usize;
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
    pub fn base64_to_binary_safe_u16(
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
    pub fn atomic_base64_to_binary_safe_u16(
        p0: *const u16,
        p1: usize,
        p2: *mut i8,
        p3: *mut usize,
        p4: base64_options,
        p5: last_chunk_handling_options,
        p6: bool,
    ) -> result;
    #[link_name = "Cr_z_adler32"]
    pub fn cr_z_adler32(p0: usize, p1: *const u8, p2: u32) -> usize;
    #[link_name = "_ZNSt4__Cr8ios_base16__call_callbacksENS0_5eventE"]
    pub fn __call_callbacks(p0: *mut ios_base, p1: ios_base_event);
    #[link_name = "_ZNSt4__Cr8ios_base7copyfmtERKS0_"]
    pub fn copyfmt(p0: *mut ios_base, p1: *const ios_base);
    #[link_name = "_ZNSt4__Cr20__get_collation_nameEPKc"]
    pub fn __get_collation_name(p0: *mut basic_string<i8>, p1: *const i8);
    #[link_name = "_ZNSt4__Cr15__get_classnameEPKcb"]
    pub fn __get_classname(p0: *const i8, p1: bool) -> u16;
    #[link_name = "_ZNKSt4__Cr23__match_any_but_newlineIcE6__execERNS_7__stateIcEE"]
    pub fn __exec(p0: *const __match_any_but_newline, p1: *mut __state);
    #[link_name = "temporal_rs_AnyCalendarKind_get_for_str"]
    pub fn temporal_rs_any_calendar_kind_get_for_str(p0: DiplomatStringView) -> usize;
    #[link_name = "temporal_rs_AnyCalendarKind_parse_temporal_calendar_string"]
    pub fn temporal_rs_any_calendar_kind_parse_temporal_calendar_string(p0: DiplomatStringView) -> usize;
    #[link_name = "temporal_rs_Calendar_identifier"]
    pub fn temporal_rs_calendar_identifier(p0: *const opaque::Calendar) -> DiplomatStringView;
    #[link_name = "temporal_rs_Calendar_kind"]
    pub fn temporal_rs_calendar_kind(p0: *const opaque::Calendar) -> CapiAnyCalendarKind;
    #[link_name = "temporal_rs_Duration_create"]
    pub fn temporal_rs_duration_create(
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
    ) -> TemporalRsDurationCreateResult;
    #[link_name = "temporal_rs_Duration_from_partial_duration"]
    pub fn temporal_rs_duration_from_partial_duration(
        p0: CapiPartialDuration,
    ) -> TemporalRsDurationFromPartialDurationResult;
    #[link_name = "temporal_rs_Duration_from_utf8"]
    pub fn temporal_rs_duration_from_utf8(p0: DiplomatStringView) -> TemporalRsDurationFromUtf8Result;
    #[link_name = "temporal_rs_Duration_from_utf16"]
    pub fn temporal_rs_duration_from_utf16(p0: DiplomatString16View) -> TemporalRsDurationFromUtf16Result;
    #[link_name = "temporal_rs_Duration_years"]
    pub fn temporal_rs_duration_years(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_months"]
    pub fn temporal_rs_duration_months(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_weeks"]
    pub fn temporal_rs_duration_weeks(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_days"]
    pub fn temporal_rs_duration_days(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_hours"]
    pub fn temporal_rs_duration_hours(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_minutes"]
    pub fn temporal_rs_duration_minutes(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_seconds"]
    pub fn temporal_rs_duration_seconds(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_milliseconds"]
    pub fn temporal_rs_duration_milliseconds(p0: *const Duration) -> isize;
    #[link_name = "temporal_rs_Duration_microseconds"]
    pub fn temporal_rs_duration_microseconds(p0: *const Duration) -> f64;
    #[link_name = "temporal_rs_Duration_nanoseconds"]
    pub fn temporal_rs_duration_nanoseconds(p0: *const Duration) -> f64;
    #[link_name = "temporal_rs_Duration_sign"]
    pub fn temporal_rs_duration_sign(p0: *const Duration) -> Sign;
    #[link_name = "temporal_rs_Duration_abs"]
    pub fn temporal_rs_duration_abs(p0: *const Duration) -> *mut Duration;
    #[link_name = "temporal_rs_Duration_negated"]
    pub fn temporal_rs_duration_negated(p0: *const Duration) -> *mut Duration;
    #[link_name = "temporal_rs_Duration_add"]
    pub fn temporal_rs_duration_add(p0: *const Duration, p1: *const Duration) -> TemporalRsDurationAddResult;
    #[link_name = "temporal_rs_Duration_subtract"]
    pub fn temporal_rs_duration_subtract(p0: *const Duration, p1: *const Duration) -> TemporalRsDurationSubtractResult;
    #[link_name = "temporal_rs_Duration_to_string"]
    pub fn temporal_rs_duration_to_string(
        p0: *const Duration,
        p1: CapiToStringRoundingOptions,
        p2: *mut DiplomatWrite,
    ) -> TemporalRsDurationToStringResult;
    #[link_name = "temporal_rs_Duration_round_with_provider"]
    pub fn temporal_rs_duration_round_with_provider(
        p0: *const Duration,
        p1: CapiRoundingOptions,
        p2: RelativeTo,
        p3: *const Provider,
    ) -> TemporalRsDurationRoundWithProviderResult;
    #[link_name = "temporal_rs_Duration_compare_with_provider"]
    pub fn temporal_rs_duration_compare_with_provider(
        p0: *const Duration,
        p1: *const Duration,
        p2: RelativeTo,
        p3: *const Provider,
    ) -> TemporalRsDurationCompareWithProviderResult;
    #[link_name = "temporal_rs_Duration_total_with_provider"]
    pub fn temporal_rs_duration_total_with_provider(
        p0: *const Duration,
        p1: CapiUnit,
        p2: RelativeTo,
        p3: *const Provider,
    ) -> TemporalRsDurationTotalWithProviderResult;
    #[link_name = "temporal_rs_Duration_clone"]
    pub fn temporal_rs_duration_clone(p0: *const Duration) -> *mut Duration;
    #[link_name = "temporal_rs_Duration_destroy"]
    pub fn temporal_rs_duration_destroy(p0: *mut Duration);
    #[link_name = "temporal_rs_I128Nanoseconds_is_valid"]
    pub fn temporal_rs_i128_nanoseconds_is_valid(p0: CapiI128Nanoseconds) -> bool;
    #[link_name = "temporal_rs_Instant_try_new"]
    pub fn temporal_rs_instant_try_new(p0: CapiI128Nanoseconds) -> TemporalRsInstantTryNewResult;
    #[link_name = "temporal_rs_Instant_from_epoch_milliseconds"]
    pub fn temporal_rs_instant_from_epoch_milliseconds(p0: isize) -> TemporalRsInstantFromEpochMillisecondsResult;
    #[link_name = "temporal_rs_Instant_from_utf8"]
    pub fn temporal_rs_instant_from_utf8(p0: DiplomatStringView) -> TemporalRsInstantFromUtf8Result;
    #[link_name = "temporal_rs_Instant_from_utf16"]
    pub fn temporal_rs_instant_from_utf16(p0: DiplomatString16View) -> TemporalRsInstantFromUtf16Result;
    #[link_name = "temporal_rs_Instant_add"]
    pub fn temporal_rs_instant_add(p0: *const Instant, p1: *const Duration) -> TemporalRsInstantAddResult;
    #[link_name = "temporal_rs_Instant_subtract"]
    pub fn temporal_rs_instant_subtract(p0: *const Instant, p1: *const Duration) -> TemporalRsInstantSubtractResult;
    #[link_name = "temporal_rs_Instant_since"]
    pub fn temporal_rs_instant_since(
        p0: *const Instant,
        p1: *const Instant,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsInstantSinceResult;
    #[link_name = "temporal_rs_Instant_until"]
    pub fn temporal_rs_instant_until(
        p0: *const Instant,
        p1: *const Instant,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsInstantUntilResult;
    #[link_name = "temporal_rs_Instant_round"]
    pub fn temporal_rs_instant_round(p0: *const Instant, p1: CapiRoundingOptions) -> TemporalRsInstantRoundResult;
    #[link_name = "temporal_rs_Instant_compare"]
    pub fn temporal_rs_instant_compare(p0: *const Instant, p1: *const Instant) -> i8;
    #[link_name = "temporal_rs_Instant_epoch_milliseconds"]
    pub fn temporal_rs_instant_epoch_milliseconds(p0: *const Instant) -> isize;
    #[link_name = "temporal_rs_Instant_epoch_nanoseconds"]
    pub fn temporal_rs_instant_epoch_nanoseconds(p0: *const Instant) -> CapiI128Nanoseconds;
    #[link_name = "temporal_rs_Instant_to_ixdtf_string_with_provider"]
    pub fn temporal_rs_instant_to_ixdtf_string_with_provider(
        p0: *const Instant,
        p1: TimeZoneOption,
        p2: CapiToStringRoundingOptions,
        p3: *const Provider,
        p4: *mut DiplomatWrite,
    ) -> TemporalRsInstantToIxdtfStringWithProviderResult;
    #[link_name = "temporal_rs_Instant_to_zoned_date_time_iso_with_provider"]
    pub fn temporal_rs_instant_to_zoned_date_time_iso_with_provider(
        p0: *const Instant,
        p1: CapiTimeZone,
        p2: *const Provider,
    ) -> TemporalRsInstantToZonedDateTimeIsoWithProviderResult;
    #[link_name = "temporal_rs_Instant_clone"]
    pub fn temporal_rs_instant_clone(p0: *const Instant) -> *mut Instant;
    #[link_name = "temporal_rs_Instant_destroy"]
    pub fn temporal_rs_instant_destroy(p0: *mut Instant);
    #[link_name = "temporal_rs_OwnedRelativeTo_from_utf8_with_provider"]
    pub fn temporal_rs_owned_relative_to_from_utf8_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> TemporalRsOwnedRelativeToFromUtf8WithProviderResult;
    #[link_name = "temporal_rs_OwnedRelativeTo_from_utf16_with_provider"]
    pub fn temporal_rs_owned_relative_to_from_utf16_with_provider(
        p0: DiplomatString16View,
        p1: *const Provider,
    ) -> TemporalRsOwnedRelativeToFromUtf16WithProviderResult;
    #[link_name = "temporal_rs_ParsedDate_from_utf8"]
    pub fn temporal_rs_parsed_date_from_utf8(p0: DiplomatStringView) -> TemporalRsParsedDateFromUtf8Result;
    #[link_name = "temporal_rs_ParsedDate_from_utf16"]
    pub fn temporal_rs_parsed_date_from_utf16(p0: DiplomatString16View) -> TemporalRsParsedDateFromUtf16Result;
    #[link_name = "temporal_rs_ParsedDate_year_month_from_utf8"]
    pub fn temporal_rs_parsed_date_year_month_from_utf8(
        p0: DiplomatStringView,
    ) -> TemporalRsParsedDateYearMonthFromUtf8Result;
    #[link_name = "temporal_rs_ParsedDate_year_month_from_utf16"]
    pub fn temporal_rs_parsed_date_year_month_from_utf16(
        p0: DiplomatString16View,
    ) -> TemporalRsParsedDateYearMonthFromUtf16Result;
    #[link_name = "temporal_rs_ParsedDate_month_day_from_utf8"]
    pub fn temporal_rs_parsed_date_month_day_from_utf8(
        p0: DiplomatStringView,
    ) -> TemporalRsParsedDateMonthDayFromUtf8Result;
    #[link_name = "temporal_rs_ParsedDate_month_day_from_utf16"]
    pub fn temporal_rs_parsed_date_month_day_from_utf16(
        p0: DiplomatString16View,
    ) -> TemporalRsParsedDateMonthDayFromUtf16Result;
    #[link_name = "temporal_rs_ParsedDate_destroy"]
    pub fn temporal_rs_parsed_date_destroy(p0: *mut ParsedDate);
    #[link_name = "temporal_rs_ParsedDateTime_from_utf8"]
    pub fn temporal_rs_parsed_date_time_from_utf8(p0: DiplomatStringView) -> TemporalRsParsedDateTimeFromUtf8Result;
    #[link_name = "temporal_rs_ParsedDateTime_from_utf16"]
    pub fn temporal_rs_parsed_date_time_from_utf16(p0: DiplomatString16View)
    -> TemporalRsParsedDateTimeFromUtf16Result;
    #[link_name = "temporal_rs_ParsedDateTime_destroy"]
    pub fn temporal_rs_parsed_date_time_destroy(p0: *mut ParsedDateTime);
    #[link_name = "temporal_rs_ParsedZonedDateTime_from_utf8_with_provider"]
    pub fn temporal_rs_parsed_zoned_date_time_from_utf8_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> TemporalRsParsedZonedDateTimeFromUtf8WithProviderResult;
    #[link_name = "temporal_rs_ParsedZonedDateTime_from_utf16_with_provider"]
    pub fn temporal_rs_parsed_zoned_date_time_from_utf16_with_provider(
        p0: DiplomatString16View,
        p1: *const Provider,
    ) -> TemporalRsParsedZonedDateTimeFromUtf16WithProviderResult;
    #[link_name = "temporal_rs_ParsedZonedDateTime_destroy"]
    pub fn temporal_rs_parsed_zoned_date_time_destroy(p0: *mut ParsedZonedDateTime);
    #[link_name = "temporal_rs_PlainDate_try_new"]
    pub fn temporal_rs_plain_date_try_new(
        p0: i32,
        p1: u8,
        p2: u8,
        p3: CapiAnyCalendarKind,
    ) -> TemporalRsPlainDateTryNewResult;
    #[link_name = "temporal_rs_PlainDate_from_partial"]
    pub fn temporal_rs_plain_date_from_partial(p0: CapiPartialDate, p1: usize) -> TemporalRsPlainDateFromPartialResult;
    #[link_name = "temporal_rs_PlainDate_from_parsed"]
    pub fn temporal_rs_plain_date_from_parsed(p0: *const ParsedDate) -> TemporalRsPlainDateFromParsedResult;
    #[link_name = "temporal_rs_PlainDate_with"]
    pub fn temporal_rs_plain_date_with(
        p0: *const PlainDate,
        p1: CapiPartialDate,
        p2: usize,
    ) -> TemporalRsPlainDateWithResult;
    #[link_name = "temporal_rs_PlainDate_with_calendar"]
    pub fn temporal_rs_plain_date_with_calendar(p0: *const PlainDate, p1: CapiAnyCalendarKind) -> *mut PlainDate;
    #[link_name = "temporal_rs_PlainDate_calendar"]
    pub fn temporal_rs_plain_date_calendar(p0: *const PlainDate) -> *const opaque::Calendar;
    #[link_name = "temporal_rs_PlainDate_add"]
    pub fn temporal_rs_plain_date_add(
        p0: *const PlainDate,
        p1: *const Duration,
        p2: usize,
    ) -> TemporalRsPlainDateAddResult;
    #[link_name = "temporal_rs_PlainDate_subtract"]
    pub fn temporal_rs_plain_date_subtract(
        p0: *const PlainDate,
        p1: *const Duration,
        p2: usize,
    ) -> TemporalRsPlainDateSubtractResult;
    #[link_name = "temporal_rs_PlainDate_until"]
    pub fn temporal_rs_plain_date_until(
        p0: *const PlainDate,
        p1: *const PlainDate,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainDateUntilResult;
    #[link_name = "temporal_rs_PlainDate_since"]
    pub fn temporal_rs_plain_date_since(
        p0: *const PlainDate,
        p1: *const PlainDate,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainDateSinceResult;
    #[link_name = "temporal_rs_PlainDate_equals"]
    pub fn temporal_rs_plain_date_equals(p0: *const PlainDate, p1: *const PlainDate) -> bool;
    #[link_name = "temporal_rs_PlainDate_compare"]
    pub fn temporal_rs_plain_date_compare(p0: *const PlainDate, p1: *const PlainDate) -> i8;
    #[link_name = "temporal_rs_PlainDate_year"]
    pub fn temporal_rs_plain_date_year(p0: *const PlainDate) -> i32;
    #[link_name = "temporal_rs_PlainDate_month"]
    pub fn temporal_rs_plain_date_month(p0: *const PlainDate) -> u8;
    #[link_name = "temporal_rs_PlainDate_month_code"]
    pub fn temporal_rs_plain_date_month_code(p0: *const PlainDate, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainDate_day"]
    pub fn temporal_rs_plain_date_day(p0: *const PlainDate) -> u8;
    #[link_name = "temporal_rs_PlainDate_day_of_week"]
    pub fn temporal_rs_plain_date_day_of_week(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_day_of_year"]
    pub fn temporal_rs_plain_date_day_of_year(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_week_of_year"]
    pub fn temporal_rs_plain_date_week_of_year(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_year_of_week"]
    pub fn temporal_rs_plain_date_year_of_week(p0: *const PlainDate) -> usize;
    #[link_name = "temporal_rs_PlainDate_days_in_week"]
    pub fn temporal_rs_plain_date_days_in_week(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_days_in_month"]
    pub fn temporal_rs_plain_date_days_in_month(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_days_in_year"]
    pub fn temporal_rs_plain_date_days_in_year(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_months_in_year"]
    pub fn temporal_rs_plain_date_months_in_year(p0: *const PlainDate) -> u16;
    #[link_name = "temporal_rs_PlainDate_in_leap_year"]
    pub fn temporal_rs_plain_date_in_leap_year(p0: *const PlainDate) -> bool;
    #[link_name = "temporal_rs_PlainDate_era"]
    pub fn temporal_rs_plain_date_era(p0: *const PlainDate, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainDate_era_year"]
    pub fn temporal_rs_plain_date_era_year(p0: *const PlainDate) -> usize;
    #[link_name = "temporal_rs_PlainDate_to_plain_date_time"]
    pub fn temporal_rs_plain_date_to_plain_date_time(
        p0: *const PlainDate,
        p1: *const PlainTime,
    ) -> TemporalRsPlainDateToPlainDateTimeResult;
    #[link_name = "temporal_rs_PlainDate_to_plain_month_day"]
    pub fn temporal_rs_plain_date_to_plain_month_day(p0: *const PlainDate) -> TemporalRsPlainDateToPlainMonthDayResult;
    #[link_name = "temporal_rs_PlainDate_to_plain_year_month"]
    pub fn temporal_rs_plain_date_to_plain_year_month(
        p0: *const PlainDate,
    ) -> TemporalRsPlainDateToPlainYearMonthResult;
    #[link_name = "temporal_rs_PlainDate_to_zoned_date_time_with_provider"]
    pub fn temporal_rs_plain_date_to_zoned_date_time_with_provider(
        p0: *const PlainDate,
        p1: CapiTimeZone,
        p2: *const PlainTime,
        p3: *const Provider,
    ) -> TemporalRsPlainDateToZonedDateTimeWithProviderResult;
    #[link_name = "temporal_rs_PlainDate_epoch_ms_for_utc"]
    pub fn temporal_rs_plain_date_epoch_ms_for_utc(p0: *const PlainDate) -> TemporalRsPlainDateEpochMsForUtcResult;
    #[link_name = "temporal_rs_PlainDate_to_ixdtf_string"]
    pub fn temporal_rs_plain_date_to_ixdtf_string(
        p0: *const PlainDate,
        p1: CapiDisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    #[link_name = "temporal_rs_PlainDate_clone"]
    pub fn temporal_rs_plain_date_clone(p0: *const PlainDate) -> *mut PlainDate;
    #[link_name = "temporal_rs_PlainDate_destroy"]
    pub fn temporal_rs_plain_date_destroy(p0: *mut PlainDate);
    #[link_name = "temporal_rs_PlainDateTime_try_new"]
    pub fn temporal_rs_plain_date_time_try_new(
        p0: i32,
        p1: u8,
        p2: u8,
        p3: u8,
        p4: u8,
        p5: u8,
        p6: u16,
        p7: u16,
        p8: u16,
        p9: CapiAnyCalendarKind,
    ) -> TemporalRsPlainDateTimeTryNewResult;
    #[link_name = "temporal_rs_PlainDateTime_from_partial"]
    pub fn temporal_rs_plain_date_time_from_partial(
        p0: CapiPartialDateTime,
        p1: usize,
    ) -> TemporalRsPlainDateTimeFromPartialResult;
    #[link_name = "temporal_rs_PlainDateTime_from_parsed"]
    pub fn temporal_rs_plain_date_time_from_parsed(
        p0: *const ParsedDateTime,
    ) -> TemporalRsPlainDateTimeFromParsedResult;
    #[link_name = "temporal_rs_PlainDateTime_with"]
    pub fn temporal_rs_plain_date_time_with(
        p0: *const PlainDateTime,
        p1: CapiPartialDateTime,
        p2: usize,
    ) -> TemporalRsPlainDateTimeWithResult;
    #[link_name = "temporal_rs_PlainDateTime_with_time"]
    pub fn temporal_rs_plain_date_time_with_time(
        p0: *const PlainDateTime,
        p1: *const PlainTime,
    ) -> TemporalRsPlainDateTimeWithTimeResult;
    #[link_name = "temporal_rs_PlainDateTime_with_calendar"]
    pub fn temporal_rs_plain_date_time_with_calendar(
        p0: *const PlainDateTime,
        p1: CapiAnyCalendarKind,
    ) -> *mut PlainDateTime;
    #[link_name = "temporal_rs_PlainDateTime_hour"]
    pub fn temporal_rs_plain_date_time_hour(p0: *const PlainDateTime) -> u8;
    #[link_name = "temporal_rs_PlainDateTime_minute"]
    pub fn temporal_rs_plain_date_time_minute(p0: *const PlainDateTime) -> u8;
    #[link_name = "temporal_rs_PlainDateTime_second"]
    pub fn temporal_rs_plain_date_time_second(p0: *const PlainDateTime) -> u8;
    #[link_name = "temporal_rs_PlainDateTime_millisecond"]
    pub fn temporal_rs_plain_date_time_millisecond(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_microsecond"]
    pub fn temporal_rs_plain_date_time_microsecond(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_nanosecond"]
    pub fn temporal_rs_plain_date_time_nanosecond(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_calendar"]
    pub fn temporal_rs_plain_date_time_calendar(p0: *const PlainDateTime) -> *const opaque::Calendar;
    #[link_name = "temporal_rs_PlainDateTime_year"]
    pub fn temporal_rs_plain_date_time_year(p0: *const PlainDateTime) -> i32;
    #[link_name = "temporal_rs_PlainDateTime_month"]
    pub fn temporal_rs_plain_date_time_month(p0: *const PlainDateTime) -> u8;
    #[link_name = "temporal_rs_PlainDateTime_month_code"]
    pub fn temporal_rs_plain_date_time_month_code(p0: *const PlainDateTime, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainDateTime_day"]
    pub fn temporal_rs_plain_date_time_day(p0: *const PlainDateTime) -> u8;
    #[link_name = "temporal_rs_PlainDateTime_day_of_week"]
    pub fn temporal_rs_plain_date_time_day_of_week(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_day_of_year"]
    pub fn temporal_rs_plain_date_time_day_of_year(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_week_of_year"]
    pub fn temporal_rs_plain_date_time_week_of_year(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_year_of_week"]
    pub fn temporal_rs_plain_date_time_year_of_week(p0: *const PlainDateTime) -> usize;
    #[link_name = "temporal_rs_PlainDateTime_days_in_week"]
    pub fn temporal_rs_plain_date_time_days_in_week(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_days_in_month"]
    pub fn temporal_rs_plain_date_time_days_in_month(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_days_in_year"]
    pub fn temporal_rs_plain_date_time_days_in_year(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_months_in_year"]
    pub fn temporal_rs_plain_date_time_months_in_year(p0: *const PlainDateTime) -> u16;
    #[link_name = "temporal_rs_PlainDateTime_in_leap_year"]
    pub fn temporal_rs_plain_date_time_in_leap_year(p0: *const PlainDateTime) -> bool;
    #[link_name = "temporal_rs_PlainDateTime_era"]
    pub fn temporal_rs_plain_date_time_era(p0: *const PlainDateTime, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainDateTime_era_year"]
    pub fn temporal_rs_plain_date_time_era_year(p0: *const PlainDateTime) -> usize;
    #[link_name = "temporal_rs_PlainDateTime_add"]
    pub fn temporal_rs_plain_date_time_add(
        p0: *const PlainDateTime,
        p1: *const Duration,
        p2: usize,
    ) -> TemporalRsPlainDateTimeAddResult;
    #[link_name = "temporal_rs_PlainDateTime_subtract"]
    pub fn temporal_rs_plain_date_time_subtract(
        p0: *const PlainDateTime,
        p1: *const Duration,
        p2: usize,
    ) -> TemporalRsPlainDateTimeSubtractResult;
    #[link_name = "temporal_rs_PlainDateTime_until"]
    pub fn temporal_rs_plain_date_time_until(
        p0: *const PlainDateTime,
        p1: *const PlainDateTime,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainDateTimeUntilResult;
    #[link_name = "temporal_rs_PlainDateTime_since"]
    pub fn temporal_rs_plain_date_time_since(
        p0: *const PlainDateTime,
        p1: *const PlainDateTime,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainDateTimeSinceResult;
    #[link_name = "temporal_rs_PlainDateTime_equals"]
    pub fn temporal_rs_plain_date_time_equals(p0: *const PlainDateTime, p1: *const PlainDateTime) -> bool;
    #[link_name = "temporal_rs_PlainDateTime_compare"]
    pub fn temporal_rs_plain_date_time_compare(p0: *const PlainDateTime, p1: *const PlainDateTime) -> i8;
    #[link_name = "temporal_rs_PlainDateTime_round"]
    pub fn temporal_rs_plain_date_time_round(
        p0: *const PlainDateTime,
        p1: CapiRoundingOptions,
    ) -> TemporalRsPlainDateTimeRoundResult;
    #[link_name = "temporal_rs_PlainDateTime_to_plain_date"]
    pub fn temporal_rs_plain_date_time_to_plain_date(p0: *const PlainDateTime) -> *mut PlainDate;
    #[link_name = "temporal_rs_PlainDateTime_to_plain_time"]
    pub fn temporal_rs_plain_date_time_to_plain_time(p0: *const PlainDateTime) -> *mut PlainTime;
    #[link_name = "temporal_rs_PlainDateTime_to_zoned_date_time_with_provider"]
    pub fn temporal_rs_plain_date_time_to_zoned_date_time_with_provider(
        p0: *const PlainDateTime,
        p1: CapiTimeZone,
        p2: CapiDisambiguation,
        p3: *const Provider,
    ) -> TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult;
    #[link_name = "temporal_rs_PlainDateTime_epoch_ms_for_utc"]
    pub fn temporal_rs_plain_date_time_epoch_ms_for_utc(
        p0: *const PlainDateTime,
    ) -> TemporalRsPlainDateTimeEpochMsForUtcResult;
    #[link_name = "temporal_rs_PlainDateTime_to_ixdtf_string"]
    pub fn temporal_rs_plain_date_time_to_ixdtf_string(
        p0: *const PlainDateTime,
        p1: CapiToStringRoundingOptions,
        p2: CapiDisplayCalendar,
        p3: *mut DiplomatWrite,
    ) -> TemporalRsPlainDateTimeToIxdtfStringResult;
    #[link_name = "temporal_rs_PlainDateTime_clone"]
    pub fn temporal_rs_plain_date_time_clone(p0: *const PlainDateTime) -> *mut PlainDateTime;
    #[link_name = "temporal_rs_PlainDateTime_destroy"]
    pub fn temporal_rs_plain_date_time_destroy(p0: *mut PlainDateTime);
    #[link_name = "temporal_rs_PlainMonthDay_try_new_with_overflow"]
    pub fn temporal_rs_plain_month_day_try_new_with_overflow(
        p0: u8,
        p1: u8,
        p2: CapiAnyCalendarKind,
        p3: CapiArithmeticOverflow,
        p4: usize,
    ) -> TemporalRsPlainMonthDayTryNewWithOverflowResult;
    #[link_name = "temporal_rs_PlainMonthDay_from_partial"]
    pub fn temporal_rs_plain_month_day_from_partial(
        p0: CapiPartialDate,
        p1: usize,
    ) -> TemporalRsPlainMonthDayFromPartialResult;
    #[link_name = "temporal_rs_PlainMonthDay_from_parsed"]
    pub fn temporal_rs_plain_month_day_from_parsed(p0: *const ParsedDate) -> TemporalRsPlainMonthDayFromParsedResult;
    #[link_name = "temporal_rs_PlainMonthDay_with"]
    pub fn temporal_rs_plain_month_day_with(
        p0: *const PlainMonthDay,
        p1: CapiPartialDate,
        p2: usize,
    ) -> TemporalRsPlainMonthDayWithResult;
    #[link_name = "temporal_rs_PlainMonthDay_equals"]
    pub fn temporal_rs_plain_month_day_equals(p0: *const PlainMonthDay, p1: *const PlainMonthDay) -> bool;
    #[link_name = "temporal_rs_PlainMonthDay_day"]
    pub fn temporal_rs_plain_month_day_day(p0: *const PlainMonthDay) -> u8;
    #[link_name = "temporal_rs_PlainMonthDay_calendar"]
    pub fn temporal_rs_plain_month_day_calendar(p0: *const PlainMonthDay) -> *const opaque::Calendar;
    #[link_name = "temporal_rs_PlainMonthDay_month_code"]
    pub fn temporal_rs_plain_month_day_month_code(p0: *const PlainMonthDay, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainMonthDay_to_plain_date"]
    pub fn temporal_rs_plain_month_day_to_plain_date(
        p0: *const PlainMonthDay,
        p1: PartialDateOption,
    ) -> TemporalRsPlainMonthDayToPlainDateResult;
    #[link_name = "temporal_rs_PlainMonthDay_epoch_ms_for_utc"]
    pub fn temporal_rs_plain_month_day_epoch_ms_for_utc(
        p0: *const PlainMonthDay,
    ) -> TemporalRsPlainMonthDayEpochMsForUtcResult;
    #[link_name = "temporal_rs_PlainMonthDay_to_ixdtf_string"]
    pub fn temporal_rs_plain_month_day_to_ixdtf_string(
        p0: *const PlainMonthDay,
        p1: CapiDisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    #[link_name = "temporal_rs_PlainMonthDay_clone"]
    pub fn temporal_rs_plain_month_day_clone(p0: *const PlainMonthDay) -> *mut PlainMonthDay;
    #[link_name = "temporal_rs_PlainMonthDay_destroy"]
    pub fn temporal_rs_plain_month_day_destroy(p0: *mut PlainMonthDay);
    #[link_name = "temporal_rs_PlainTime_try_new"]
    pub fn temporal_rs_plain_time_try_new(
        p0: u8,
        p1: u8,
        p2: u8,
        p3: u16,
        p4: u16,
        p5: u16,
    ) -> TemporalRsPlainTimeTryNewResult;
    #[link_name = "temporal_rs_PlainTime_from_partial"]
    pub fn temporal_rs_plain_time_from_partial(p0: CapiPartialTime, p1: usize) -> TemporalRsPlainTimeFromPartialResult;
    #[link_name = "temporal_rs_PlainTime_epoch_ms_for_utc"]
    pub fn temporal_rs_plain_time_epoch_ms_for_utc(p0: *const PlainTime) -> TemporalRsPlainTimeEpochMsForUtcResult;
    #[link_name = "temporal_rs_PlainTime_with"]
    pub fn temporal_rs_plain_time_with(
        p0: *const PlainTime,
        p1: CapiPartialTime,
        p2: usize,
    ) -> TemporalRsPlainTimeWithResult;
    #[link_name = "temporal_rs_PlainTime_from_utf8"]
    pub fn temporal_rs_plain_time_from_utf8(p0: DiplomatStringView) -> TemporalRsPlainTimeFromUtf8Result;
    #[link_name = "temporal_rs_PlainTime_from_utf16"]
    pub fn temporal_rs_plain_time_from_utf16(p0: DiplomatString16View) -> TemporalRsPlainTimeFromUtf16Result;
    #[link_name = "temporal_rs_PlainTime_hour"]
    pub fn temporal_rs_plain_time_hour(p0: *const PlainTime) -> u8;
    #[link_name = "temporal_rs_PlainTime_minute"]
    pub fn temporal_rs_plain_time_minute(p0: *const PlainTime) -> u8;
    #[link_name = "temporal_rs_PlainTime_second"]
    pub fn temporal_rs_plain_time_second(p0: *const PlainTime) -> u8;
    #[link_name = "temporal_rs_PlainTime_millisecond"]
    pub fn temporal_rs_plain_time_millisecond(p0: *const PlainTime) -> u16;
    #[link_name = "temporal_rs_PlainTime_microsecond"]
    pub fn temporal_rs_plain_time_microsecond(p0: *const PlainTime) -> u16;
    #[link_name = "temporal_rs_PlainTime_nanosecond"]
    pub fn temporal_rs_plain_time_nanosecond(p0: *const PlainTime) -> u16;
    #[link_name = "temporal_rs_PlainTime_add"]
    pub fn temporal_rs_plain_time_add(p0: *const PlainTime, p1: *const Duration) -> TemporalRsPlainTimeAddResult;
    #[link_name = "temporal_rs_PlainTime_subtract"]
    pub fn temporal_rs_plain_time_subtract(
        p0: *const PlainTime,
        p1: *const Duration,
    ) -> TemporalRsPlainTimeSubtractResult;
    #[link_name = "temporal_rs_PlainTime_until"]
    pub fn temporal_rs_plain_time_until(
        p0: *const PlainTime,
        p1: *const PlainTime,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainTimeUntilResult;
    #[link_name = "temporal_rs_PlainTime_since"]
    pub fn temporal_rs_plain_time_since(
        p0: *const PlainTime,
        p1: *const PlainTime,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainTimeSinceResult;
    #[link_name = "temporal_rs_PlainTime_equals"]
    pub fn temporal_rs_plain_time_equals(p0: *const PlainTime, p1: *const PlainTime) -> bool;
    #[link_name = "temporal_rs_PlainTime_compare"]
    pub fn temporal_rs_plain_time_compare(p0: *const PlainTime, p1: *const PlainTime) -> i8;
    #[link_name = "temporal_rs_PlainTime_round"]
    pub fn temporal_rs_plain_time_round(
        p0: *const PlainTime,
        p1: CapiRoundingOptions,
    ) -> TemporalRsPlainTimeRoundResult;
    #[link_name = "temporal_rs_PlainTime_to_ixdtf_string"]
    pub fn temporal_rs_plain_time_to_ixdtf_string(
        p0: *const PlainTime,
        p1: CapiToStringRoundingOptions,
        p2: *mut DiplomatWrite,
    ) -> TemporalRsPlainTimeToIxdtfStringResult;
    #[link_name = "temporal_rs_PlainTime_clone"]
    pub fn temporal_rs_plain_time_clone(p0: *const PlainTime) -> *mut PlainTime;
    #[link_name = "temporal_rs_PlainTime_destroy"]
    pub fn temporal_rs_plain_time_destroy(p0: *mut PlainTime);
    #[link_name = "temporal_rs_PlainYearMonth_try_new_with_overflow"]
    pub fn temporal_rs_plain_year_month_try_new_with_overflow(
        p0: i32,
        p1: u8,
        p2: u16,
        p3: CapiAnyCalendarKind,
        p4: CapiArithmeticOverflow,
    ) -> TemporalRsPlainYearMonthTryNewWithOverflowResult;
    #[link_name = "temporal_rs_PlainYearMonth_from_partial"]
    pub fn temporal_rs_plain_year_month_from_partial(
        p0: CapiPartialDate,
        p1: usize,
    ) -> TemporalRsPlainYearMonthFromPartialResult;
    #[link_name = "temporal_rs_PlainYearMonth_from_parsed"]
    pub fn temporal_rs_plain_year_month_from_parsed(p0: *const ParsedDate) -> TemporalRsPlainYearMonthFromParsedResult;
    #[link_name = "temporal_rs_PlainYearMonth_with"]
    pub fn temporal_rs_plain_year_month_with(
        p0: *const PlainYearMonth,
        p1: CapiPartialDate,
        p2: usize,
    ) -> TemporalRsPlainYearMonthWithResult;
    #[link_name = "temporal_rs_PlainYearMonth_year"]
    pub fn temporal_rs_plain_year_month_year(p0: *const PlainYearMonth) -> i32;
    #[link_name = "temporal_rs_PlainYearMonth_month"]
    pub fn temporal_rs_plain_year_month_month(p0: *const PlainYearMonth) -> u8;
    #[link_name = "temporal_rs_PlainYearMonth_month_code"]
    pub fn temporal_rs_plain_year_month_month_code(p0: *const PlainYearMonth, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainYearMonth_in_leap_year"]
    pub fn temporal_rs_plain_year_month_in_leap_year(p0: *const PlainYearMonth) -> bool;
    #[link_name = "temporal_rs_PlainYearMonth_days_in_month"]
    pub fn temporal_rs_plain_year_month_days_in_month(p0: *const PlainYearMonth) -> u16;
    #[link_name = "temporal_rs_PlainYearMonth_days_in_year"]
    pub fn temporal_rs_plain_year_month_days_in_year(p0: *const PlainYearMonth) -> u16;
    #[link_name = "temporal_rs_PlainYearMonth_months_in_year"]
    pub fn temporal_rs_plain_year_month_months_in_year(p0: *const PlainYearMonth) -> u16;
    #[link_name = "temporal_rs_PlainYearMonth_era"]
    pub fn temporal_rs_plain_year_month_era(p0: *const PlainYearMonth, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_PlainYearMonth_era_year"]
    pub fn temporal_rs_plain_year_month_era_year(p0: *const PlainYearMonth) -> usize;
    #[link_name = "temporal_rs_PlainYearMonth_calendar"]
    pub fn temporal_rs_plain_year_month_calendar(p0: *const PlainYearMonth) -> *const opaque::Calendar;
    #[link_name = "temporal_rs_PlainYearMonth_add"]
    pub fn temporal_rs_plain_year_month_add(
        p0: *const PlainYearMonth,
        p1: *const Duration,
        p2: CapiArithmeticOverflow,
    ) -> TemporalRsPlainYearMonthAddResult;
    #[link_name = "temporal_rs_PlainYearMonth_subtract"]
    pub fn temporal_rs_plain_year_month_subtract(
        p0: *const PlainYearMonth,
        p1: *const Duration,
        p2: CapiArithmeticOverflow,
    ) -> TemporalRsPlainYearMonthSubtractResult;
    #[link_name = "temporal_rs_PlainYearMonth_until"]
    pub fn temporal_rs_plain_year_month_until(
        p0: *const PlainYearMonth,
        p1: *const PlainYearMonth,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainYearMonthUntilResult;
    #[link_name = "temporal_rs_PlainYearMonth_since"]
    pub fn temporal_rs_plain_year_month_since(
        p0: *const PlainYearMonth,
        p1: *const PlainYearMonth,
        p2: CapiDifferenceSettings,
    ) -> TemporalRsPlainYearMonthSinceResult;
    #[link_name = "temporal_rs_PlainYearMonth_equals"]
    pub fn temporal_rs_plain_year_month_equals(p0: *const PlainYearMonth, p1: *const PlainYearMonth) -> bool;
    #[link_name = "temporal_rs_PlainYearMonth_compare"]
    pub fn temporal_rs_plain_year_month_compare(p0: *const PlainYearMonth, p1: *const PlainYearMonth) -> i8;
    #[link_name = "temporal_rs_PlainYearMonth_to_plain_date"]
    pub fn temporal_rs_plain_year_month_to_plain_date(
        p0: *const PlainYearMonth,
        p1: PartialDateOption,
    ) -> TemporalRsPlainYearMonthToPlainDateResult;
    #[link_name = "temporal_rs_PlainYearMonth_epoch_ms_for_utc"]
    pub fn temporal_rs_plain_year_month_epoch_ms_for_utc(
        p0: *const PlainYearMonth,
    ) -> TemporalRsPlainYearMonthEpochMsForUtcResult;
    #[link_name = "temporal_rs_PlainYearMonth_to_ixdtf_string"]
    pub fn temporal_rs_plain_year_month_to_ixdtf_string(
        p0: *const PlainYearMonth,
        p1: CapiDisplayCalendar,
        p2: *mut DiplomatWrite,
    );
    #[link_name = "temporal_rs_PlainYearMonth_clone"]
    pub fn temporal_rs_plain_year_month_clone(p0: *const PlainYearMonth) -> *mut PlainYearMonth;
    #[link_name = "temporal_rs_PlainYearMonth_destroy"]
    pub fn temporal_rs_plain_year_month_destroy(p0: *mut PlainYearMonth);
    #[link_name = "temporal_rs_Provider_new_zoneinfo64"]
    pub fn temporal_rs_provider_new_zoneinfo64(p0: DiplomatU32View) -> TemporalRsProviderNewZoneinfo64Result;
    #[link_name = "temporal_rs_Provider_empty"]
    pub fn temporal_rs_provider_empty() -> *mut Provider;
    #[link_name = "temporal_rs_Provider_destroy"]
    pub fn temporal_rs_provider_destroy(p0: *mut Provider);
    #[link_name = "temporal_rs_TimeZone_try_from_identifier_str_with_provider"]
    pub fn temporal_rs_time_zone_try_from_identifier_str_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> TemporalRsTimeZoneTryFromIdentifierStrWithProviderResult;
    #[link_name = "temporal_rs_TimeZone_try_from_offset_str"]
    pub fn temporal_rs_time_zone_try_from_offset_str(
        p0: DiplomatStringView,
    ) -> TemporalRsTimeZoneTryFromOffsetStrResult;
    #[link_name = "temporal_rs_TimeZone_try_from_str_with_provider"]
    pub fn temporal_rs_time_zone_try_from_str_with_provider(
        p0: DiplomatStringView,
        p1: *const Provider,
    ) -> TemporalRsTimeZoneTryFromStrWithProviderResult;
    #[link_name = "temporal_rs_TimeZone_identifier_with_provider"]
    pub fn temporal_rs_time_zone_identifier_with_provider(
        p0: CapiTimeZone,
        p1: *const Provider,
        p2: *mut DiplomatWrite,
    ) -> TemporalRsTimeZoneIdentifierWithProviderResult;
    #[link_name = "temporal_rs_TimeZone_utc_with_provider"]
    pub fn temporal_rs_time_zone_utc_with_provider(p0: *const Provider) -> TemporalRsTimeZoneUtcWithProviderResult;
    #[link_name = "temporal_rs_TimeZone_zero"]
    pub fn temporal_rs_time_zone_zero() -> CapiTimeZone;
    #[link_name = "temporal_rs_ZonedDateTime_try_new_with_provider"]
    pub fn temporal_rs_zoned_date_time_try_new_with_provider(
        p0: CapiI128Nanoseconds,
        p1: CapiAnyCalendarKind,
        p2: CapiTimeZone,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeTryNewWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_from_partial_with_provider"]
    pub fn temporal_rs_zoned_date_time_from_partial_with_provider(
        p0: CapiPartialZonedDateTime,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: *const Provider,
    ) -> TemporalRsZonedDateTimeFromPartialWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_from_parsed_with_provider"]
    pub fn temporal_rs_zoned_date_time_from_parsed_with_provider(
        p0: *const ParsedZonedDateTime,
        p1: CapiDisambiguation,
        p2: CapiOffsetDisambiguation,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeFromParsedWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_epoch_milliseconds"]
    pub fn temporal_rs_zoned_date_time_epoch_milliseconds(p0: *const ZonedDateTime) -> isize;
    #[link_name = "temporal_rs_ZonedDateTime_epoch_nanoseconds"]
    pub fn temporal_rs_zoned_date_time_epoch_nanoseconds(p0: *const ZonedDateTime) -> CapiI128Nanoseconds;
    #[link_name = "temporal_rs_ZonedDateTime_offset_nanoseconds"]
    pub fn temporal_rs_zoned_date_time_offset_nanoseconds(p0: *const ZonedDateTime) -> isize;
    #[link_name = "temporal_rs_ZonedDateTime_to_instant"]
    pub fn temporal_rs_zoned_date_time_to_instant(p0: *const ZonedDateTime) -> *mut Instant;
    #[link_name = "temporal_rs_ZonedDateTime_with_with_provider"]
    pub fn temporal_rs_zoned_date_time_with_with_provider(
        p0: *const ZonedDateTime,
        p1: CapiPartialZonedDateTime,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const Provider,
    ) -> TemporalRsZonedDateTimeWithWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_with_timezone_with_provider"]
    pub fn temporal_rs_zoned_date_time_with_timezone_with_provider(
        p0: *const ZonedDateTime,
        p1: CapiTimeZone,
        p2: *const Provider,
    ) -> TemporalRsZonedDateTimeWithTimezoneWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_timezone"]
    pub fn temporal_rs_zoned_date_time_timezone(p0: *const ZonedDateTime) -> CapiTimeZone;
    #[link_name = "temporal_rs_ZonedDateTime_compare_instant"]
    pub fn temporal_rs_zoned_date_time_compare_instant(p0: *const ZonedDateTime, p1: *const ZonedDateTime) -> i8;
    #[link_name = "temporal_rs_ZonedDateTime_equals_with_provider"]
    pub fn temporal_rs_zoned_date_time_equals_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: *const Provider,
    ) -> TemporalRsZonedDateTimeEqualsWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_offset"]
    pub fn temporal_rs_zoned_date_time_offset(
        p0: *const ZonedDateTime,
        p1: *mut DiplomatWrite,
    ) -> TemporalRsZonedDateTimeOffsetResult;
    #[link_name = "temporal_rs_ZonedDateTime_start_of_day_with_provider"]
    pub fn temporal_rs_zoned_date_time_start_of_day_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Provider,
    ) -> TemporalRsZonedDateTimeStartOfDayWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider"]
    pub fn temporal_rs_zoned_date_time_get_time_zone_transition_with_provider(
        p0: *const ZonedDateTime,
        p1: CapiTransitionDirection,
        p2: *const Provider,
    ) -> TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_hours_in_day_with_provider"]
    pub fn temporal_rs_zoned_date_time_hours_in_day_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Provider,
    ) -> TemporalRsZonedDateTimeHoursInDayWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_to_plain_datetime"]
    pub fn temporal_rs_zoned_date_time_to_plain_datetime(p0: *const ZonedDateTime) -> *mut PlainDateTime;
    #[link_name = "temporal_rs_ZonedDateTime_to_plain_date"]
    pub fn temporal_rs_zoned_date_time_to_plain_date(p0: *const ZonedDateTime) -> *mut PlainDate;
    #[link_name = "temporal_rs_ZonedDateTime_to_plain_time"]
    pub fn temporal_rs_zoned_date_time_to_plain_time(p0: *const ZonedDateTime) -> *mut PlainTime;
    #[link_name = "temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider"]
    pub fn temporal_rs_zoned_date_time_to_ixdtf_string_with_provider(
        p0: *const ZonedDateTime,
        p1: CapiDisplayOffset,
        p2: CapiDisplayTimeZone,
        p3: CapiDisplayCalendar,
        p4: CapiToStringRoundingOptions,
        p5: *const Provider,
        p6: *mut DiplomatWrite,
    ) -> TemporalRsZonedDateTimeToIxdtfStringWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_with_calendar"]
    pub fn temporal_rs_zoned_date_time_with_calendar(
        p0: *const ZonedDateTime,
        p1: CapiAnyCalendarKind,
    ) -> *mut ZonedDateTime;
    #[link_name = "temporal_rs_ZonedDateTime_with_plain_time_and_provider"]
    pub fn temporal_rs_zoned_date_time_with_plain_time_and_provider(
        p0: *const ZonedDateTime,
        p1: *const PlainTime,
        p2: *const Provider,
    ) -> TemporalRsZonedDateTimeWithPlainTimeAndProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_add_with_provider"]
    pub fn temporal_rs_zoned_date_time_add_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Duration,
        p2: usize,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeAddWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_subtract_with_provider"]
    pub fn temporal_rs_zoned_date_time_subtract_with_provider(
        p0: *const ZonedDateTime,
        p1: *const Duration,
        p2: usize,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeSubtractWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_until_with_provider"]
    pub fn temporal_rs_zoned_date_time_until_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: CapiDifferenceSettings,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeUntilWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_since_with_provider"]
    pub fn temporal_rs_zoned_date_time_since_with_provider(
        p0: *const ZonedDateTime,
        p1: *const ZonedDateTime,
        p2: CapiDifferenceSettings,
        p3: *const Provider,
    ) -> TemporalRsZonedDateTimeSinceWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_round_with_provider"]
    pub fn temporal_rs_zoned_date_time_round_with_provider(
        p0: *const ZonedDateTime,
        p1: CapiRoundingOptions,
        p2: *const Provider,
    ) -> TemporalRsZonedDateTimeRoundWithProviderResult;
    #[link_name = "temporal_rs_ZonedDateTime_hour"]
    pub fn temporal_rs_zoned_date_time_hour(p0: *const ZonedDateTime) -> u8;
    #[link_name = "temporal_rs_ZonedDateTime_minute"]
    pub fn temporal_rs_zoned_date_time_minute(p0: *const ZonedDateTime) -> u8;
    #[link_name = "temporal_rs_ZonedDateTime_second"]
    pub fn temporal_rs_zoned_date_time_second(p0: *const ZonedDateTime) -> u8;
    #[link_name = "temporal_rs_ZonedDateTime_millisecond"]
    pub fn temporal_rs_zoned_date_time_millisecond(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_microsecond"]
    pub fn temporal_rs_zoned_date_time_microsecond(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_nanosecond"]
    pub fn temporal_rs_zoned_date_time_nanosecond(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_calendar"]
    pub fn temporal_rs_zoned_date_time_calendar(p0: *const ZonedDateTime) -> *const opaque::Calendar;
    #[link_name = "temporal_rs_ZonedDateTime_year"]
    pub fn temporal_rs_zoned_date_time_year(p0: *const ZonedDateTime) -> i32;
    #[link_name = "temporal_rs_ZonedDateTime_month"]
    pub fn temporal_rs_zoned_date_time_month(p0: *const ZonedDateTime) -> u8;
    #[link_name = "temporal_rs_ZonedDateTime_month_code"]
    pub fn temporal_rs_zoned_date_time_month_code(p0: *const ZonedDateTime, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_ZonedDateTime_day"]
    pub fn temporal_rs_zoned_date_time_day(p0: *const ZonedDateTime) -> u8;
    #[link_name = "temporal_rs_ZonedDateTime_day_of_week"]
    pub fn temporal_rs_zoned_date_time_day_of_week(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_day_of_year"]
    pub fn temporal_rs_zoned_date_time_day_of_year(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_week_of_year"]
    pub fn temporal_rs_zoned_date_time_week_of_year(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_year_of_week"]
    pub fn temporal_rs_zoned_date_time_year_of_week(p0: *const ZonedDateTime) -> usize;
    #[link_name = "temporal_rs_ZonedDateTime_days_in_week"]
    pub fn temporal_rs_zoned_date_time_days_in_week(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_days_in_month"]
    pub fn temporal_rs_zoned_date_time_days_in_month(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_days_in_year"]
    pub fn temporal_rs_zoned_date_time_days_in_year(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_months_in_year"]
    pub fn temporal_rs_zoned_date_time_months_in_year(p0: *const ZonedDateTime) -> u16;
    #[link_name = "temporal_rs_ZonedDateTime_in_leap_year"]
    pub fn temporal_rs_zoned_date_time_in_leap_year(p0: *const ZonedDateTime) -> bool;
    #[link_name = "temporal_rs_ZonedDateTime_era"]
    pub fn temporal_rs_zoned_date_time_era(p0: *const ZonedDateTime, p1: *mut DiplomatWrite);
    #[link_name = "temporal_rs_ZonedDateTime_era_year"]
    pub fn temporal_rs_zoned_date_time_era_year(p0: *const ZonedDateTime) -> usize;
    #[link_name = "temporal_rs_ZonedDateTime_clone"]
    pub fn temporal_rs_zoned_date_time_clone(p0: *const ZonedDateTime) -> *mut ZonedDateTime;
    #[link_name = "temporal_rs_ZonedDateTime_destroy"]
    pub fn temporal_rs_zoned_date_time_destroy(p0: *mut ZonedDateTime);
}

#[cfg(feature = "unittests")]
unsafe extern "C" {
    pub fn fcntl(p0: i32, p1: i32) -> i32;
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
    #[link_name = "_ZN4absl9SymbolizeEPKvPci"]
    pub fn symbolize(p0: *const rt::c_void, p1: *mut i8, p2: i32) -> bool;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl11ReadOneWordEv"]
    pub fn read_one_word(p0: *const FlagImpl) -> isize;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl11ReadOneBoolEv"]
    pub fn read_one_bool(p0: *const FlagImpl) -> bool;
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl4ReadEPv"]
    pub fn read(p0: *const FlagImpl, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl14flags_internal8FlagImpl11SetCallbackEPFvvE"]
    pub fn set_callback(p0: *mut FlagImpl, p1: Option<unsafe extern "C" fn()>);
    #[link_name = "_ZNK4absl14flags_internal8FlagImpl4NameEv"]
    pub fn name(p0: *const FlagImpl) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZN4absl14flags_internal23RegisterCommandLineFlagERNS_15CommandLineFlagEPKc"]
    pub fn register_command_line_flag(p0: *mut CommandLineFlag, p1: *const i8) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPbPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEE"]
    pub fn absl_parse_flag(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut bool, p2: *mut basic_string<i8>) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPmPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEE"]
    pub fn absl_parse_flag_usize(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: *mut usize,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl14flags_internal13AbslParseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPNS1_12basic_stringIcS4_NS1_9allocatorIcEEEESA_"]
    pub fn absl_parse_flag_string(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: *mut basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl14flags_internal15AbslUnparseFlagENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEE"]
    pub fn absl_unparse_flag(p0: *mut basic_string<i8>, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl14flags_internal7UnparseEb"]
    pub fn unparse(p0: *mut basic_string<i8>, p1: bool);
    #[link_name = "_ZN4absl14flags_internal7UnparseEm"]
    pub fn unparse_usize(p0: *mut basic_string<i8>, p1: usize);
    #[link_name = "_ZN4absl20ParseAbseilFlagsOnlyEiPPcRNSt4__Cr6vectorIS0_NS2_9allocatorIS0_EEEERNS3_INS_16UnrecognizedFlagENS4_IS8_EEEE"]
    pub fn parse_abseil_flags_only(
        p0: i32,
        p1: *mut *mut i8,
        p2: *mut VectorI8PtrAllocator,
        p3: *mut VectorUnrecognizedFlag,
    );
    #[link_name = "_ZN4absl16ParseCommandLineEiPPc"]
    pub fn parse_command_line(p0: *mut VectorI8PtrAllocator, p1: i32, p2: *mut *mut i8);
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilderC1EPKc"]
    pub fn construct_with_exprtext(p0: *mut CheckOpMessageBuilder, p1: *const i8);
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilder7ForVar2Ev"]
    pub fn for_var2(p0: *mut CheckOpMessageBuilder) -> *mut basic_ostream;
    #[link_name = "_ZN4absl12log_internal21CheckOpMessageBuilder9NewStringEv"]
    pub fn new_string(p0: *mut CheckOpMessageBuilder) -> *const i8;
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamViewC1ERNS1_14LogMessageDataE"]
    pub fn construct_with_message_data(p0: *mut OstreamView, p1: *mut LogMessageData);
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamViewD1Ev"]
    pub fn destroy_2(p0: *mut OstreamView);
    #[link_name = "_ZN4absl12log_internal10LogMessage11OstreamView6streamEv"]
    pub fn stream(p0: *mut OstreamView) -> *mut basic_ostream;
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS_11LogSeverityE"]
    pub fn construct_with_file_and_severity(p0: *mut LogMessage, p1: *const i8, p2: i32, p3: LogSeverity);
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS1_10WarningTagE"]
    pub fn construct_with_file_and_warning_tag(p0: *mut LogMessage, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal10LogMessageC1EPKciNS1_8ErrorTagE"]
    pub fn construct_with_file_and_error_tag(p0: *mut LogMessage, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal10LogMessageD1Ev"]
    pub fn destroy(p0: *mut LogMessage);
    #[link_name = "_ZN4absl12log_internal10LogMessage10WithPerrorEv"]
    pub fn with_perror(p0: *mut LogMessage) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessagelsERKNSt4__Cr12basic_stringIcNS2_11char_traitsIcEENS2_9allocatorIcEEEE"]
    pub fn shl(p0: *mut LogMessage, p1: *const basic_string<i8>) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessagelsENSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEE"]
    pub fn shl_string_view(p0: *mut LogMessage, p1: basic_string_view<i8, CharTraitsI8>) -> *mut LogMessage;
    #[link_name = "_ZN4absl12log_internal10LogMessage5FlushEv"]
    pub fn flush(p0: *mut LogMessage);
    #[link_name = "_ZN4absl12log_internal10LogMessage19CopyToEncodedBufferILNS1_10StringTypeE0EEEvNSt4__Cr17basic_string_viewIcNS4_11char_traitsIcEEEE"]
    pub fn copy_to_encoded_buffer_literal(p0: *mut LogMessage, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl12log_internal10LogMessage19CopyToEncodedBufferILNS1_10StringTypeE1EEEvNSt4__Cr17basic_string_viewIcNS4_11char_traitsIcEEEE"]
    pub fn copy_to_encoded_buffer_not_literal(p0: *mut LogMessage, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalC1EPKci"]
    pub fn construct_with_file(p0: *mut LogMessageFatal, p1: *const i8, p2: i32);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalC1EPKciS3_"]
    pub fn construct_with_file_and_failure_msg(p0: *mut LogMessageFatal, p1: *const i8, p2: i32, p3: *const i8);
    #[link_name = "_ZN4absl12log_internal15LogMessageFatalD1Ev"]
    pub fn destroy_3(p0: *mut LogMessageFatal) -> !;
    #[link_name = "_ZN4absl15random_internal24InitDiscreteDistributionEPNSt4__Cr6vectorIdNS1_9allocatorIdEEEE"]
    pub fn init_discrete_distribution(p0: *mut VectorF64PairAllocator, p1: *mut VectorF64Allocator);
    #[link_name = "_ZN4absl15random_internal24GetEntropyFromRandenPoolEPvm"]
    pub fn get_entropy_from_randen_pool(p0: *mut rt::c_void, p1: usize);
    #[link_name = "_ZN4absl15random_internal6RandenC1Ev"]
    pub fn construct(p0: *mut Randen);
    #[link_name = "_ZN4absl15random_internal11RandenHwAes8GenerateEPKvPv"]
    pub fn generate(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal11RandenHwAes6AbsorbEPKvPv"]
    pub fn absorb(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal10RandenSlow8GenerateEPKvPv"]
    pub fn generate_2(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl15random_internal10RandenSlow6AbsorbEPKvPv"]
    pub fn absorb_2(p0: *const rt::c_void, p1: *mut rt::c_void);
    #[link_name = "_ZN4absl9CUnescapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEES9_"]
    pub fn c_unescape(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: *mut basic_string<i8>,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl7CEscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn c_escape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl19WebSafeBase64EscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn web_safe_base64_escape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl21WebSafeBase64UnescapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEE"]
    pub fn web_safe_base64_unescape(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut basic_string<i8>) -> bool;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS0_7VoidPtrENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl(p0: usize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_string_view(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal14ConvertBoolArgEbPNS0_14FormatSinkImplE"]
    pub fn convert_bool_arg(p0: bool, p1: *mut FormatSinkImpl) -> bool;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEcNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_i8(p0: i8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEaNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_i8_2(p0: i8, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplEsNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_i16(p0: i16, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplElNS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_isize(p0: isize, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS_6int128ENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_int128(p0: int128, p1: FormatConversionSpecImpl, p2: *mut FormatSinkImpl) -> u8;
    #[link_name = "_ZN4absl19str_format_internal17FormatConvertImplENS_7uint128ENS0_24FormatConversionSpecImplEPNS0_14FormatSinkImplE"]
    pub fn format_convert_impl_uint128(
        p0: rt::Words<u64, u64>,
        p1: FormatConversionSpecImpl,
        p2: *mut FormatSinkImpl,
    ) -> u8;
    #[link_name = "_ZN4absl19str_format_internal13FormatUntypedENS0_17FormatRawSinkImplENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn format_untyped(p0: FormatRawSinkImpl, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>) -> bool;
    #[link_name = "_ZN4absl19str_format_internal10AppendPackEPNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn append_pack(
        p0: *mut basic_string<i8>,
        p1: UntypedFormatSpecImpl,
        p2: Span<FormatArgImpl>,
    ) -> *mut basic_string<i8>;
    #[link_name = "_ZN4absl19str_format_internal10FormatPackENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn format_pack(p0: *mut basic_string<i8>, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>);
    #[link_name = "_ZN4absl19str_format_internal7FprintFEP8_IO_FILENS0_21UntypedFormatSpecImplENS_4SpanIKNS0_13FormatArgImplEEE"]
    pub fn fprint_f(p0: *mut IOFILE, p1: UntypedFormatSpecImpl, p2: Span<FormatArgImpl>) -> i32;
    #[link_name = "_ZN4absl16strings_internal13StringifySink6AppendENSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEE"]
    pub fn append(p0: *mut StringifySink, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl10SimpleAtodENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPd"]
    pub fn simple_atod(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut f64) -> bool;
    #[link_name = "_ZN4absl16numbers_internal16safe_strto8_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPai"]
    pub fn safe_strto8_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut i8, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto16_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPsi"]
    pub fn safe_strto16_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut i16, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto32_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPii"]
    pub fn safe_strto32_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut i32, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strto64_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPli"]
    pub fn safe_strto64_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut isize, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal17safe_strtou8_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPhi"]
    pub fn safe_strtou8_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut u8, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou16_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPti"]
    pub fn safe_strtou16_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut u16, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou32_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPji"]
    pub fn safe_strtou32_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut u32, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal18safe_strtou64_baseENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEPmi"]
    pub fn safe_strtou64_base(p0: basic_string_view<i8, CharTraitsI8>, p1: *mut usize, p2: i32) -> bool;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEiPc"]
    pub fn fast_int_to_buffer(p0: i32, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferElPc"]
    pub fn fast_int_to_buffer_isize(p0: isize, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEmPc"]
    pub fn fast_int_to_buffer_usize(p0: usize, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16strings_internal9CatPiecesESt16initializer_listINSt4__Cr17basic_string_viewIcNS2_11char_traitsIcEEEEE"]
    pub fn cat_pieces(p0: *mut basic_string<i8>, p1: InitializerListStringView);
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumE"]
    pub fn str_append(p0: *mut basic_string<i8>, p1: *const AlphaNum);
    #[link_name = "_ZN4absl13StrReplaceAllENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEESt16initializer_listINS0_4pairIS4_S4_EEE"]
    pub fn str_replace_all(
        p0: *mut basic_string<i8>,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: initializer_list<PairStringViewBasicStringViewStringView>,
    );
    #[link_name = "_ZNK4absl6ByChar4FindENSt4__Cr17basic_string_viewIcNS1_11char_traitsIcEEEEm"]
    pub fn find(
        p0: *const ByChar,
        p1: basic_string_view<i8, CharTraitsI8>,
        p2: usize,
    ) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZN4absl5Mutex11lock_sharedEv"]
    pub fn lock_shared(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex13unlock_sharedEv"]
    pub fn unlock_shared(p0: *mut Mutex);
    #[link_name = "AbslInternalSleepFor"]
    pub fn absl_internal_sleep_for(p0: crate::lib::absl::time::time::Duration);
    #[link_name = "_ZN4absl8DurationpLES0_"]
    pub fn add_assign(
        p0: *mut crate::lib::absl::time::time::Duration,
        p1: crate::lib::absl::time::time::Duration,
    ) -> *mut crate::lib::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmIES0_"]
    pub fn sub_assign(
        p0: *mut crate::lib::absl::time::time::Duration,
        p1: crate::lib::absl::time::time::Duration,
    ) -> *mut crate::lib::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmLEl"]
    pub fn mul_assign(
        p0: *mut crate::lib::absl::time::time::Duration,
        p1: isize,
    ) -> *mut crate::lib::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationmLEd"]
    pub fn mul_assign_f64(
        p0: *mut crate::lib::absl::time::time::Duration,
        p1: f64,
    ) -> *mut crate::lib::absl::time::time::Duration;
    #[link_name = "_ZN4absl8DurationdVEl"]
    pub fn div_assign(
        p0: *mut crate::lib::absl::time::time::Duration,
        p1: isize,
    ) -> *mut crate::lib::absl::time::time::Duration;
    #[link_name = "_ZN4absl15ToDoubleSecondsENS_8DurationE"]
    pub fn to_double_seconds(p0: crate::lib::absl::time::time::Duration) -> f64;
    #[link_name = "_ZN4absl14FormatDurationENS_8DurationE"]
    pub fn format_duration(p0: *mut basic_string<i8>, p1: crate::lib::absl::time::time::Duration);
    #[link_name = "_ZN4absl13ParseDurationENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS_8DurationE"]
    pub fn parse_duration(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: *mut crate::lib::absl::time::time::Duration,
    ) -> bool;
    #[link_name = "_ZN4absl13AbslParseFlagENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEEPNS_8DurationEPNS0_12basic_stringIcS3_NS0_9allocatorIcEEEE"]
    pub fn absl_parse_flag_duration(
        p0: basic_string_view<i8, CharTraitsI8>,
        p1: *mut crate::lib::absl::time::time::Duration,
        p2: *mut basic_string<i8>,
    ) -> bool;
    #[link_name = "_ZN4absl15AbslUnparseFlagENS_8DurationE"]
    pub fn absl_unparse_flag_duration(p0: *mut basic_string<i8>, p1: crate::lib::absl::time::time::Duration);
    #[link_name = "_ZN6icu_786Locale10getDefaultEv"]
    pub fn get_default() -> *const Locale;
    #[link_name = "_ZNK6icu_7810UnicodeSeteqERKS0_"]
    pub fn eq_unicode_set(p0: *const UnicodeSet, p1: *const UnicodeSet) -> bool;
    #[link_name = "_ZN4Json17CharReaderBuilderC1Ev"]
    pub fn construct_10(p0: *mut CharReaderBuilder);
    #[link_name = "_ZN4Json17CharReaderBuilderD1Ev"]
    pub fn destroy_33(p0: *mut CharReaderBuilder);
    #[link_name = "_ZNK4Json17CharReaderBuilder13newCharReaderEv"]
    pub fn new_char_reader(p0: *const CharReaderBuilder) -> *mut CharReader;
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"]
    pub fn construct_from_value_type(p0: *mut Value, p1: ValueType);
    #[link_name = "_ZN4Json5ValueC1Ed"]
    pub fn construct_from_f64_2(p0: *mut Value, p1: f64);
    #[link_name = "_ZN4Json5ValueC1ERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEE"]
    pub fn construct_from_string(p0: *mut Value, p1: *const basic_string<i8>);
    #[link_name = "_ZN4Json5ValueC1Eb"]
    pub fn construct_from_bool(p0: *mut Value, p1: bool);
    #[link_name = "_ZN4Json5ValueC1ERKS0_"]
    pub fn construct_copy_value(p0: *mut Value, p1: *const Value);
    #[link_name = "_ZN4Json5ValueC1EOS0_"]
    pub fn construct_move_value(p0: *mut Value, p1: *mut Value);
    #[link_name = "_ZN4Json5ValueD1Ev"]
    pub fn destroy_34(p0: *mut Value);
    #[link_name = "_ZN4Json5ValueaSERKS0_"]
    pub fn assign_value(p0: *mut Value, p1: *const Value) -> *mut Value;
    #[link_name = "_ZN4Json5ValueaSEOS0_"]
    pub fn assign_move_value(p0: *mut Value, p1: *mut Value) -> *mut Value;
    #[link_name = "_ZNK4Json5Value4sizeEv"]
    pub fn size_2(p0: *const Value) -> u32;
    #[link_name = "_ZN4Json5Value6appendERKS0_"]
    pub fn append_value(p0: *mut Value, p1: *const Value) -> *mut Value;
    #[link_name = "_ZN4Json5ValueixEPKc"]
    pub fn index(p0: *mut Value, p1: *const i8) -> *mut Value;
    #[link_name = "_ZN4Json5ValueixERKNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEE"]
    pub fn index_string(p0: *mut Value, p1: *const basic_string<i8>) -> *mut Value;
    #[link_name = "_ZN4Json11writeStringERKNS_12StreamWriter7FactoryERKNS_5ValueE"]
    pub fn write_string(p0: *mut basic_string<i8>, p1: *const StreamWriterFactory, p2: *const Value);
    #[link_name = "_ZN4Json19StreamWriterBuilderC1Ev"]
    pub fn construct_11(p0: *mut StreamWriterBuilder);
    #[link_name = "_ZN4Json19StreamWriterBuilderD1Ev"]
    pub fn destroy_35(p0: *mut StreamWriterBuilder);
    #[link_name = "_ZNSt4__Cr6__sortIRNS_6__lessIccEEPcEEvT0_S5_T_"]
    pub fn __sort_i8(p0: *mut i8, p1: *mut i8, p2: *mut __less<i8>);
    #[link_name = "_ZNSt13exception_ptrC1ERKS_"]
    pub fn construct_copy_exception_ptr(p0: *mut exception_ptr, p1: *const exception_ptr);
    #[link_name = "_ZNSt13exception_ptrD1Ev"]
    pub fn destroy_38(p0: *mut exception_ptr);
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
    pub fn __parent_path(p0: *const path) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path6__stemEv"]
    pub fn __stem(p0: *const path) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZNSt4__Cr10filesystem28recursive_directory_iteratorC1ERKNS0_4pathENS0_17directory_optionsEPNS_10error_codeE"]
    pub fn construct_with_p(
        p0: *mut recursive_directory_iterator,
        p1: *const path,
        p2: directory_options,
        p3: *mut error_code,
    );
    #[link_name = "_ZNKSt4__Cr10filesystem28recursive_directory_iterator13__dereferenceEv"]
    pub fn __dereference_2(p0: *const recursive_directory_iterator) -> *const directory_entry;
    #[link_name = "_ZNSt4__Cr10filesystem28recursive_directory_iterator11__incrementEPNS_10error_codeE"]
    pub fn __increment_2(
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
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state10__sub_waitERNS_11unique_lockINS_5mutexEEE"]
    pub fn __sub_wait(p0: *mut __assoc_sub_state, p1: *mut unique_lock);
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state4waitEv"]
    pub fn wait(p0: *mut __assoc_sub_state);
    #[link_name = "_ZNSt4__Cr17__assoc_sub_state9__executeEv"]
    pub fn __execute(p0: *mut __assoc_sub_state);
}

#[cfg(feature = "torque_base")]
unsafe extern "C" {
    #[link_name = "_ZNSt4__Cr17bad_function_callD1Ev"]
    pub fn destroy_39(p0: *mut bad_function_call);
    #[link_name = "_ZNSt19bad_optional_accessD1Ev"]
    pub fn destroy_44(p0: *mut bad_optional_access);
}

#[cfg(feature = "tests")]
unsafe extern "C" {
    pub fn nan(p0: *const i8) -> f64;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_f"]
    pub fn to_chars(p0: *mut i8, p1: *mut i8, p2: f32) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_d"]
    pub fn to_chars_f64(p0: *mut i8, p1: *mut i8, p2: f64) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_e"]
    pub fn to_chars_rtf80(p0: *mut i8, p1: *mut i8, p2: rt::InMemory<[u64; 3]>) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_fNS_12chars_formatE"]
    pub fn to_chars_with_fmt(p0: *mut i8, p1: *mut i8, p2: f32, p3: chars_format) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_dNS_12chars_formatE"]
    pub fn to_chars_f64_with_fmt(p0: *mut i8, p1: *mut i8, p2: f64, p3: chars_format) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_eNS_12chars_formatE"]
    pub fn to_chars_rtf80_with_fmt(
        p0: *mut i8,
        p1: *mut i8,
        p2: rt::InMemory<[u64; 3]>,
        p3: chars_format,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_fNS_12chars_formatEi"]
    pub fn to_chars_with_fmt_and_precision(
        p0: *mut i8,
        p1: *mut i8,
        p2: f32,
        p3: chars_format,
        p4: i32,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_dNS_12chars_formatEi"]
    pub fn to_chars_f64_with_fmt_and_precision(
        p0: *mut i8,
        p1: *mut i8,
        p2: f64,
        p3: chars_format,
        p4: i32,
    ) -> to_chars_result;
    #[link_name = "_ZNSt4__Cr8to_charsEPcS0_eNS_12chars_formatEi"]
    pub fn to_chars_rtf80_with_fmt_and_precision(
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
    #[link_name = "_Exit"]
    pub fn _exit(p0: i32) -> !;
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
    pub fn wcslen_with_s(p0: *const i32) -> usize;
    pub fn clone(
        p0: Option<unsafe extern "C" fn(*mut rt::c_void) -> i32>,
        p1: *mut rt::c_void,
        p2: i32,
        p3: *mut rt::c_void,
    ) -> i32;
    pub fn mincore(p0: *mut rt::c_void, p1: usize, p2: *mut u8) -> i32;
    #[link_name = "_ZN4absl19GetCurrentTimeNanosEv"]
    pub fn get_current_time_nanos() -> isize;
    #[link_name = "_ZNSt4__Cr6chrono12steady_clock3nowEv"]
    pub fn now_2() -> usize;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock3nowEv"]
    pub fn now_3() -> usize;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock11from_time_tEl"]
    pub fn from_time_t(p0: isize) -> usize;
    #[link_name = "_ZNSt4__Cr18condition_variableD1Ev"]
    pub fn destroy_36(p0: *mut condition_variable);
    #[link_name = "_ZNSt4__Cr18condition_variable10notify_allEv"]
    pub fn notify_all(p0: *mut condition_variable);
    #[link_name = "_ZNSt4__Cr10filesystem18directory_iteratorC1ERKNS0_4pathEPNS_10error_codeENS0_17directory_optionsE"]
    pub fn construct_with_path(
        p0: *mut directory_iterator,
        p1: *const path,
        p2: *mut error_code,
        p3: directory_options,
    );
    #[link_name = "_ZNSt4__Cr10filesystem18directory_iterator11__incrementEPNS_10error_codeE"]
    pub fn __increment(p0: *mut directory_iterator, p1: *mut error_code) -> *mut directory_iterator;
    #[link_name = "_ZNKSt4__Cr10filesystem18directory_iterator13__dereferenceEv"]
    pub fn __dereference(p0: *const directory_iterator) -> *const directory_entry;
    #[link_name = "_ZNSt4__Cr10filesystem8__statusERKNS0_4pathEPNS_10error_codeE"]
    pub fn __status(p0: *mut file_status, p1: *const path, p2: *mut error_code);
    #[link_name = "_ZNKSt4__Cr10filesystem4path9__compareENS_17basic_string_viewIcNS_11char_traitsIcEEEE"]
    pub fn __compare(p0: *const path, p1: basic_string_view<i8, CharTraitsI8>) -> i32;
    #[link_name = "_ZNKSt4__Cr10filesystem4path16__root_directoryEv"]
    pub fn __root_directory(p0: *const path) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path10__filenameEv"]
    pub fn __filename(p0: *const path) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZNKSt4__Cr10filesystem4path11__extensionEv"]
    pub fn __extension(p0: *const path) -> basic_string_view<i8, CharTraitsI8>;
    #[link_name = "_ZNSt4__Cr6localeaSERKS0_"]
    pub fn assign_locale(p0: *mut locale_dir::locale, p1: *const locale_dir::locale) -> *const locale_dir::locale;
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
    pub fn init();
    #[link_name = "_ZN15partition_alloc8internal21PartitionAddressSpace20InitConfigurablePoolEmmi"]
    pub fn init_configurable_pool(p0: usize, p1: usize, p2: i32);
    #[link_name = "_ZN15partition_alloc18PartitionAllocatorC1Ev"]
    pub fn construct_15(p0: *mut PartitionAllocator);
    #[link_name = "_ZN15partition_alloc18PartitionAllocatorD1Ev"]
    pub fn destroy_48(p0: *mut PartitionAllocator);
    #[link_name = "_ZN15partition_alloc18PartitionAllocator4initENS_16PartitionOptionsE"]
    pub fn init_with_partition_options(p0: *mut PartitionAllocator, p1: *mut PartitionOptions);
    #[link_name = "_ZN15partition_alloc13PartitionRoot28EnableThreadCacheIfSupportedEv"]
    pub fn enable_thread_cache_if_supported(p0: *mut PartitionRoot);
    #[link_name = "_ZN15partition_alloc13PartitionRoot5AllocILNS_8internal10AllocFlagsE269EEEPvmPKc"]
    pub fn alloc_269(p0: *mut PartitionRoot, p1: usize, p2: *const i8) -> *mut rt::c_void;
    #[link_name = "_ZN15partition_alloc13PartitionRoot5AllocILNS_8internal10AllocFlagsE271EEEPvmPKc"]
    pub fn alloc_271(p0: *mut PartitionRoot, p1: usize, p2: *const i8) -> *mut rt::c_void;
    #[link_name = "_ZN15partition_alloc13PartitionRoot10FreeInlineILNS_8internal9FreeFlagsE1ETpTkNS_8FreeHintEJEEEvPvDpT0_"]
    pub fn free_inline(p0: *mut PartitionRoot, p1: *mut rt::c_void);
    #[link_name = "_ZN15partition_alloc13PartitionRoot18AdjustSlotSpanRingEsi"]
    pub fn adjust_slot_span_ring(p0: *mut PartitionRoot, p1: i16, p2: i32);
    #[link_name = "_ZN14allocator_shim19ConfigurePartitionsEN15partition_alloc8internal4base11StrongAliasINS_12EnableBrpTagEbEEmNS3_INS_22EnableMemoryTaggingTagEbEENS0_25TagViolationReportingModeENS_18BucketDistributionENS1_29SchedulerLoopQuarantineConfigESA_SA_NS3_INS_28EventuallyZeroFreedMemoryTagEbEENS3_INS_33EnableTighterAlignedAllocBoundTagEbEE"]
    pub fn configure_partitions(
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
    pub fn allocator(p0: usize) -> *mut PartitionRoot;
    #[link_name = "_ZN15partition_alloc11ThreadCache20SetLargestCachedSizeEm"]
    pub fn set_largest_cached_size(p0: usize);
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
    pub fn getloadavg(p0: *mut f64, p1: i32) -> i32;
    pub fn strncat(p0: *mut i8, p1: *const i8, p2: usize) -> *mut i8;
    pub fn gmtime_r(p0: *const isize, p1: *mut tm) -> *mut tm;
    pub fn gethostname(p0: *mut i8, p1: usize) -> i32;
    pub fn syscall(p0: isize, p1: *mut perf_event_attr, p2: i32, p3: i32, p4: i32, p5: usize) -> isize;
    pub fn ioctl(p0: i32, p1: usize) -> i32;
    pub fn personality(p0: usize) -> i32;
    #[link_name = "_ZNSt4__Cr6chrono12system_clock9to_time_tERKNS0_10time_pointIS1_NS0_8durationIxNS_5ratioILl1ELl1000000EEEEEEE"]
    pub fn to_time_t(p0: *const time_point<system_clock, DurationI64Micro>) -> isize;
    #[link_name = "_ZNSt4__Cr18condition_variable4waitERNS_11unique_lockINS_5mutexEEE"]
    pub fn wait_with_lk(p0: *mut condition_variable, p1: *mut unique_lock);
    #[link_name = "_ZNSt4__Cr13random_deviceC1ERKNS_12basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEEE"]
    pub fn construct_with_token(p0: *mut random_device, p1: *const basic_string<i8>);
    #[link_name = "_ZNSt4__Cr13random_deviceD1Ev"]
    pub fn destroy_45(p0: *mut random_device);
    #[link_name = "_ZNSt4__Cr13random_deviceclEv"]
    pub fn call(p0: *mut random_device) -> u32;
    pub fn pfm_initialize() -> i32;
    pub fn pfm_get_os_event_encoding(p0: *const i8, p1: i32, p2: pfm_os_t, p3: *mut rt::c_void) -> i32;
    #[link_name = "_ZNSt4__Cr8ios_base4InitC1Ev"]
    pub fn construct_16(p0: *mut IosBaseInit);
    #[link_name = "_ZNSt4__Cr8ios_base4InitD1Ev"]
    pub fn destroy_50(p0: *mut IosBaseInit);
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
    pub fn open64(p0: *const i8, p1: i32) -> i32;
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
    pub fn tmpfile() -> *mut IOFILE;
    pub fn fclose(p0: *mut IOFILE) -> i32;
    pub fn fflush(p0: *mut IOFILE) -> i32;
    #[link_name = "fopen64"]
    pub fn fopen(p0: *const i8, p1: *const i8) -> *mut IOFILE;
    pub fn fopen64(p0: *const i8, p1: *const i8) -> *mut IOFILE;
    pub fn setbuf(p0: *mut IOFILE, p1: *mut i8);
    pub fn vfprintf(p0: *mut IOFILE, p1: *const i8, p2: *mut __va_list_tag) -> i32;
    pub fn fwrite(p0: *const rt::c_void, p1: usize, p2: usize, p3: *mut IOFILE) -> usize;
    pub fn fseek(p0: *mut IOFILE, p1: isize, p2: i32) -> i32;
    pub fn ftell(p0: *mut IOFILE) -> isize;
    pub fn ferror(p0: *mut IOFILE) -> i32;
    pub fn fileno(p0: *mut IOFILE) -> i32;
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
    #[link_name = "_exit"]
    pub fn _exit_2(p0: i32) -> !;
    pub fn sysconf(p0: i32) -> isize;
    pub fn getpid() -> i32;
    pub fn unlink(p0: *const i8) -> i32;
    #[link_name = "ftruncate64"]
    pub fn ftruncate(p0: i32, p1: isize) -> i32;
    #[link_name = "syscall"]
    pub fn syscall_3(p0: isize) -> isize;
    #[link_name = "syscall"]
    pub fn syscall_2(p0: isize, p1: i32, p2: *mut usize) -> isize;
    pub fn wcstod(p0: *const i32, p1: *mut *mut i32) -> f64;
    pub fn wcstof(p0: *const i32, p1: *mut *mut i32) -> f32;
    pub fn wcstol(p0: *const i32, p1: *mut *mut i32, p2: i32) -> isize;
    pub fn wcstoul(p0: *const i32, p1: *mut *mut i32, p2: i32) -> usize;
    pub fn wcstoll(p0: *const i32, p1: *mut *mut i32, p2: i32) -> i64;
    pub fn wcstoull(p0: *const i32, p1: *mut *mut i32, p2: i32) -> u64;
    pub fn __vsnprintf_chk(p0: *mut i8, p1: usize, p2: i32, p3: usize, p4: *const i8, p5: *mut __va_list_tag) -> i32;
    #[link_name = "fread"]
    pub fn __fread_alias(p0: *mut rt::c_void, p1: usize, p2: usize, p3: *mut IOFILE) -> usize;
    #[link_name = "read"]
    pub fn __read_alias(p0: i32, p1: *mut rt::c_void, p2: usize) -> isize;
    #[link_name = "mmap64"]
    pub fn mmap(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32, p4: i32, p5: isize) -> *mut rt::c_void;
    pub fn munmap(p0: *mut rt::c_void, p1: usize) -> i32;
    pub fn mprotect(p0: *mut rt::c_void, p1: usize, p2: i32) -> i32;
    pub fn madvise(p0: *mut rt::c_void, p1: usize, p2: i32) -> i32;
    pub fn mremap(p0: *mut rt::c_void, p1: usize, p2: usize, p3: i32, p4: *mut rt::c_void) -> *mut rt::c_void;
    pub fn prctl(p0: i32, p1: i32, p2: *const rt::c_void, p3: usize, p4: *const i8) -> i32;
    #[link_name = "prctl"]
    pub fn prctl_2(p0: i32, p1: usize, p2: i32, p3: i32, p4: i32) -> i32;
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
    pub fn raw_log(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8);
    #[link_name = "_ZN4absl16raw_log_internal6RawLogENS_11LogSeverityEPKciS3_z"]
    pub fn raw_log_3(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8, p4: *const i8);
    #[link_name = "_ZN4absl16raw_log_internal6RawLogENS_11LogSeverityEPKciS3_z"]
    pub fn raw_log_2(p0: LogSeverity, p1: *const i8, p2: i32, p3: *const i8, p4: i64);
    #[link_name = "_ZN4absl13base_internal12SpinLockWaitEPNSt4__Cr6atomicIjEEiPKNS0_22SpinLockWaitTransitionENS0_14SchedulingModeE"]
    pub fn spin_lock_wait(p0: *mut AtomicU32, p1: i32, p2: *const SpinLockWaitTransition, p3: SchedulingMode) -> u32;
    #[link_name = "AbslInternalSpinLockWake"]
    pub fn absl_internal_spin_lock_wake(p0: *mut AtomicU32, p1: bool);
    #[link_name = "_ZN4absl13base_internal8StrErrorEi"]
    pub fn str_error(p0: *mut basic_string<i8>, p1: i32);
    #[link_name = "_ZN4absl13base_internal30CurrentThreadIdentityIfPresentEv"]
    pub fn current_thread_identity_if_present() -> *mut ThreadIdentity;
    #[link_name = "_ZN4absl19ThrowStdLengthErrorEPKc"]
    pub fn throw_std_length_error(p0: *const i8) -> !;
    #[link_name = "_ZN4absl12DoIgnoreLeakEPKv"]
    pub fn do_ignore_leak(p0: *const rt::c_void);
    #[link_name = "_ZN4absl13GetStackTraceEPPvii"]
    pub fn get_stack_trace(p0: *mut *mut rt::c_void, p1: i32, p2: i32) -> i32;
    #[link_name = "_ZN4absl4Cord9InlineRep9UnrefTreeEv"]
    pub fn unref_tree(p0: *mut InlineRep);
    #[link_name = "_ZNK4absl4CordcvNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEEEv"]
    pub fn to_string(p0: *mut basic_string<i8>, p1: *const Cord);
    #[link_name = "_ZN4absl4Cord15DestroyCordSlowEv"]
    pub fn destroy_cord_slow(p0: *mut Cord);
    #[link_name = "_ZNK4absl4Cord10EqualsImplERKS0_m"]
    pub fn equals_impl(p0: *const Cord, p1: *const Cord, p2: usize) -> bool;
    #[link_name = "_ZN4absl10CHexEscapeENSt4__Cr17basic_string_viewIcNS0_11char_traitsIcEEEE"]
    pub fn c_hex_escape(p0: *mut basic_string<i8>, p1: basic_string_view<i8, CharTraitsI8>);
    #[link_name = "_ZN4absl13cord_internal16RefcountAndFlags17IncrementOverflowEv"]
    pub fn increment_overflow();
    #[link_name = "_ZN4absl13cord_internal9CordzInfo18MaybeTrackCordImplERNS0_10InlineDataERKS2_NS0_18CordzUpdateTracker16MethodIdentifierE"]
    pub fn maybe_track_cord_impl(p0: *mut InlineData, p1: *const InlineData, p2: MethodIdentifier);
    #[link_name = "_ZN4absl16strings_internal13OStringStreamC1EPNSt4__Cr12basic_stringIcNS2_11char_traitsIcEENS2_9allocatorIcEEEE"]
    pub fn construct_with_str(p0: *mut OStringStream, p1: *mut basic_string<i8>);
    #[link_name = "_ZN4absl16strings_internal13OStringStreamD1Ev"]
    pub fn destroy_4(p0: *mut OStringStream);
    #[link_name = "_ZN4absl16numbers_internal15FastIntToBufferEjPc"]
    pub fn fast_int_to_buffer_u32(p0: u32, p1: *mut i8) -> *mut i8;
    #[link_name = "_ZN4absl16strings_internal12AppendPiecesEPNSt4__Cr12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEESt16initializer_listINS1_17basic_string_viewIcS4_EEE"]
    pub fn append_pieces(p0: *mut basic_string<i8>, p1: InitializerListStringView);
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_"]
    pub fn str_cat(p0: *mut basic_string<i8>, p1: *const AlphaNum, p2: *const AlphaNum);
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_S2_"]
    pub fn str_cat_with_c(p0: *mut basic_string<i8>, p1: *const AlphaNum, p2: *const AlphaNum, p3: *const AlphaNum);
    #[link_name = "_ZN4absl6StrCatERKNS_8AlphaNumES2_S2_S2_"]
    pub fn str_cat_with_c_and_d(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
        p4: *const AlphaNum,
    );
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_"]
    pub fn str_append_with_b(p0: *mut basic_string<i8>, p1: *const AlphaNum, p2: *const AlphaNum);
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_SA_"]
    pub fn str_append_with_b_and_c(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
    );
    #[link_name = "_ZN4absl9StrAppendEPNSt4__Cr12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS_8AlphaNumESA_SA_SA_"]
    pub fn str_append_with_b_and_c_and_d(
        p0: *mut basic_string<i8>,
        p1: *const AlphaNum,
        p2: *const AlphaNum,
        p3: *const AlphaNum,
        p4: *const AlphaNum,
    );
    #[link_name = "_ZN4absl24synchronization_internal13KernelTimeoutC1ENS_8DurationE"]
    pub fn construct_with_d(p0: *mut KernelTimeout, p1: crate::lib::absl::time::time::Duration);
    #[link_name = "_ZN4absl5Mutex4lockEv"]
    pub fn lock(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex6unlockEv"]
    pub fn unlock(p0: *mut Mutex);
    #[link_name = "_ZN4absl5Mutex8try_lockEv"]
    pub fn try_lock(p0: *mut Mutex) -> bool;
    #[link_name = "_ZN4absl5Mutex18ForgetDeadlockInfoEv"]
    pub fn forget_deadlock_info(p0: *mut Mutex);
    #[link_name = "_ZN4absl7CondVar6SignalEv"]
    pub fn signal(p0: *mut CondVar);
    #[link_name = "_ZN4absl7CondVar9SignalAllEv"]
    pub fn signal_all(p0: *mut CondVar);
    #[link_name = "_ZN4absl7CondVar10WaitCommonEPNS_5MutexENS_24synchronization_internal13KernelTimeoutE"]
    pub fn wait_common(p0: *mut CondVar, p1: *mut Mutex, p2: usize) -> bool;
    #[link_name = "_ZN4absl3NowEv"]
    pub fn now() -> Time;
    #[link_name = "_ZN6icu_786Locale7getRootEv"]
    pub fn get_root() -> *const Locale;
    #[link_name = "_ZN6icu_7810UnicodeSetC1Ev"]
    pub fn construct_4(p0: *mut UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSetC1ERKNS_13UnicodeStringER10UErrorCode"]
    pub fn construct_with_pattern(p0: *mut UnicodeSet, p1: *const UnicodeString, p2: *mut UErrorCode);
    #[link_name = "_ZN6icu_7810UnicodeSetD1Ev"]
    pub fn destroy_12(p0: *mut UnicodeSet);
    #[link_name = "_ZN6icu_7810UnicodeSet3setEii"]
    pub fn set(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet12containsNoneEii"]
    pub fn contains_none_i32(p0: *const UnicodeSet, p1: i32, p2: i32) -> i8;
    #[link_name = "_ZN6icu_7810UnicodeSet3addEi"]
    pub fn add(p0: *mut UnicodeSet, p1: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet6removeEii"]
    pub fn remove_i32(p0: *mut UnicodeSet, p1: i32, p2: i32) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9removeAllERKS0_"]
    pub fn remove_all(p0: *mut UnicodeSet, p1: *const UnicodeSet) -> *mut UnicodeSet;
    #[link_name = "_ZN6icu_7810UnicodeSet9closeOverEi"]
    pub fn close_over(p0: *mut UnicodeSet, p1: i32) -> *mut UnicodeSet;
    #[link_name = "_ZNK6icu_7810UnicodeSet13getRangeCountEv"]
    pub fn get_range_count(p0: *const UnicodeSet) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet13getRangeStartEi"]
    pub fn get_range_start(p0: *const UnicodeSet, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7810UnicodeSet11getRangeEndEi"]
    pub fn get_range_end(p0: *const UnicodeSet, p1: i32) -> i32;
    #[link_name = "_ZNK6icu_7813UnicodeString8char32AtEi"]
    pub fn char32_at(p0: *const UnicodeString, p1: i32) -> i32;
    #[link_name = "_ZN6icu_7813UnicodeString7toUpperERKNS_6LocaleE"]
    pub fn to_upper(p0: *mut UnicodeString, p1: *const Locale) -> *mut UnicodeString;
    #[link_name = "_ZN6icu_7813UnicodeStringC1Ei"]
    pub fn construct_from_i32(p0: *mut UnicodeString, p1: i32);
    #[link_name = "_ZN6icu_7813UnicodeStringC1EPKc"]
    pub fn construct_from_str_2(p0: *mut UnicodeString, p1: *const i8);
    #[link_name = "_ZN6icu_7813UnicodeStringD1Ev"]
    pub fn destroy_13(p0: *mut UnicodeString);
    #[link_name = "_ZNSt9exceptionD1Ev"]
    pub fn destroy_37(p0: *mut exception);
    #[link_name = "_ZNSt4__Cr13__hash_memoryEPKvm"]
    pub fn __hash_memory(p0: *const rt::c_void, p1: usize) -> usize;
    #[link_name = "_ZNSt4__Cr6localeC1Ev"]
    pub fn construct_12(p0: *mut locale_dir::locale);
    #[link_name = "_ZNSt4__Cr6localeC1ERKS0_"]
    pub fn construct_copy_locale(p0: *mut locale_dir::locale, p1: *const locale_dir::locale);
    #[link_name = "_ZNSt4__Cr6localeD1Ev"]
    pub fn destroy_40(p0: *mut locale_dir::locale);
    #[link_name = "_ZNKSt4__Cr6locale9has_facetERNS0_2idE"]
    pub fn has_facet(p0: *const locale_dir::locale, p1: *mut locale_id) -> bool;
    #[link_name = "_ZNKSt4__Cr6locale9use_facetERNS0_2idE"]
    pub fn use_facet(p0: *const locale_dir::locale, p1: *mut locale_id) -> *const locale_facet;
    #[link_name = "_ZNSt4__Cr14__shared_countD1Ev"]
    pub fn destroy_41(p0: *mut __shared_count);
    #[link_name = "_ZNSt4__Cr19__shared_weak_countD1Ev"]
    pub fn destroy_42(p0: *mut __shared_weak_count);
    #[link_name = "_ZNSt4__Cr19__shared_weak_count14__release_weakEv"]
    pub fn __release_weak(p0: *mut __shared_weak_count);
    #[link_name = "_ZNKSt4__Cr19__shared_weak_count13__get_deleterERKSt9type_info"]
    pub fn __get_deleter(p0: *const __shared_weak_count, p1: *const type_info) -> *const rt::c_void;
    #[link_name = "_ZNSt20bad_array_new_lengthC1Ev"]
    pub fn construct_13(p0: *mut bad_array_new_length);
    #[link_name = "_ZNSt20bad_array_new_lengthD1Ev"]
    pub fn destroy_43(p0: *mut bad_array_new_length);
    pub fn __cxa_demangle(p0: *const i8, p1: *mut i8, p2: *mut usize, p3: *mut i32) -> *mut i8;
    #[link_name = "_ZN7simdutf25base64_length_from_binaryEmNS_14base64_optionsE"]
    pub fn base64_length_from_binary(p0: usize, p1: base64_options) -> usize;
    #[link_name = "_ZN7simdutf16binary_to_base64EPKcmPcNS_14base64_optionsE"]
    pub fn binary_to_base64(p0: *const i8, p1: usize, p2: *mut i8, p3: base64_options) -> usize;
    #[link_name = "_ZNSt4__Cr12__next_primeEm"]
    pub fn __next_prime(p0: usize) -> usize;
    #[link_name = "_ZNSt4__Cr22__libcpp_verbose_abortEPKcz"]
    pub fn __libcpp_verbose_abort_2(p0: *const i8) -> !;
    #[link_name = "_ZNSt4__Cr22__libcpp_verbose_abortEPKcz"]
    pub fn __libcpp_verbose_abort(p0: *const i8, p1: *const i8) -> !;
    pub fn wcslen(p0: *const i32) -> usize;
    pub fn wmemcmp(p0: *const i32, p1: *const i32, p2: usize) -> i32;
    pub fn wmemchr(p0: *const i32, p1: i32, p2: usize) -> *mut i32;
    #[link_name = "_ZNKSt4__Cr8ios_base6getlocEv"]
    pub fn getloc(p0: *mut locale_dir::locale, p1: *const ios_base);
    #[link_name = "_ZNSt4__Cr8ios_baseD1Ev"]
    pub fn destroy_49(p0: *mut ios_base);
    #[link_name = "_ZNSt4__Cr8ios_base5clearEj"]
    pub fn clear(p0: *mut ios_base, p1: u32);
    #[link_name = "_ZNSt4__Cr8ios_base33__set_badbit_and_consider_rethrowEv"]
    pub fn __set_badbit_and_consider_rethrow(p0: *mut ios_base);
    #[link_name = "_ZNSt4__Cr8ios_base4initEPv"]
    pub fn init_with_sb(p0: *mut ios_base, p1: *mut rt::c_void);
    #[link_name = "_ZNSt11logic_errorC1EPKc"]
    pub fn construct_with_str_str(p0: *mut logic_error, p1: *const i8);
    #[link_name = "_ZNSt11logic_errorD1Ev"]
    pub fn destroy_51(p0: *mut logic_error);
    #[link_name = "_ZNSt16invalid_argumentD1Ev"]
    pub fn destroy_52(p0: *mut invalid_argument);
    #[link_name = "_ZNSt12length_errorD1Ev"]
    pub fn destroy_53(p0: *mut length_error);
    #[link_name = "_ZNSt12out_of_rangeD1Ev"]
    pub fn destroy_54(p0: *mut out_of_range);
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

#[cfg(feature = "v8")]
pub static stdin: rt::Extern<*mut IOFILE> = rt::Extern::new(address_of_stdin);

pub static stdout: rt::Extern<*mut IOFILE> = rt::Extern::new(address_of_stdout);

pub static stderr: rt::Extern<*mut IOFILE> = rt::Extern::new(address_of_stderr);

#[cfg(feature = "v8")]
pub static environ: rt::Extern<*mut *mut i8> = rt::Extern::new(address_of_environ);

pub static internal_log_function: rt::Extern<AtomicHook_3> =
    rt::Extern::new(address_of__ZN4absl16raw_log_internal21internal_log_functionE);

#[cfg(feature = "unittests")]
pub static command_line_flag_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN4absl15CommandLineFlagE);

#[cfg(feature = "unittests")]
pub static flag_impl_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN4absl14flags_internal8FlagImplE);

#[cfg(feature = "unittests")]
pub static k_char_null: rt::ExternConst<array<i8, 7>> =
    rt::ExternConst::new(address_of__ZN4absl12log_internal9kCharNullE);

#[cfg(feature = "unittests")]
pub static zg_: rt::ExternConst<GaussianDistributionBaseTables> =
    rt::ExternConst::new(address_of__ZN4absl15random_internal26gaussian_distribution_base3zg_E);

#[cfg(feature = "unittests")]
pub static k_property_bits: rt::ExternConst<[u8; 256]> =
    rt::ExternConst::new(address_of__ZN4absl14ascii_internal13kPropertyBitsE);

#[cfg(feature = "v8")]
pub static byte_sink_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_788ByteSinkE);

#[cfg(feature = "v8")]
pub static iterator_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_786Locale8IteratorE);

#[cfg(feature = "v8")]
pub static replaceable_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7811ReplaceableE);

#[cfg(feature = "v8")]
pub static unicode_string_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7813UnicodeStringE);

#[cfg(feature = "v8")]
pub static u_object_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_787UObjectE);

#[cfg(feature = "v8")]
pub static field_position_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7813FieldPositionE);

#[cfg(feature = "v8")]
pub static formatted_number_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVN6icu_786number15FormattedNumberE);

#[cfg(feature = "v8")]
pub static formatted_value_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVN6icu_7814FormattedValueE);

#[cfg(feature = "v8")]
pub static formatted_number_range_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVN6icu_786number20FormattedNumberRangeE);

pub static exception_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt9exception);

#[cfg(feature = "torque_base")]
pub static bad_function_call_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr17bad_function_callE);

pub static id: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE);

#[cfg(feature = "v8")]
pub static id_2: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr7collateIcE2idE);

pub static id_3: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr5ctypeIcE2idE);

#[cfg(feature = "tests")]
pub static id_4: rt::Extern<locale_id> = rt::Extern::new(address_of__ZNSt4__Cr8numpunctIcE2idE);

#[cfg(feature = "testing")]
pub static id_istreambuf_iterator: rt::Extern<locale_id> =
    rt::Extern::new(address_of__ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE);

pub static id_ostreambuf_iterator: rt::Extern<locale_id> =
    rt::Extern::new(address_of__ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE);

pub static __shared_count_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVNSt4__Cr14__shared_countE);

pub static __shared_weak_count_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr19__shared_weak_countE);

#[cfg(feature = "torque_base")]
pub static bad_optional_access_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt19bad_optional_access);

pub static basic_ostream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE);

#[cfg(feature = "v8")]
pub static zero_segment_size_: rt::Extern<usize> =
    rt::Extern::new(address_of__ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E);

pub static __libc_stack_end: rt::Extern<*mut rt::c_void> = rt::Extern::new(address_of___libc_stack_end);

#[cfg(feature = "v8")]
pub static v8_default_embedded_blob_code_: rt::ExternConst<[u8; 0]> =
    rt::ExternConst::new(address_of_v8_Default_embedded_blob_code_);

#[cfg(feature = "v8")]
pub static v8_default_embedded_blob_code_size_: rt::Extern<u32> =
    rt::Extern::new(address_of_v8_Default_embedded_blob_code_size_);

#[cfg(feature = "v8")]
pub static v8_default_embedded_blob_data_: rt::ExternConst<[u8; 0]> =
    rt::ExternConst::new(address_of_v8_Default_embedded_blob_data_);

#[cfg(feature = "v8")]
pub static v8_default_embedded_blob_data_size_: rt::Extern<u32> =
    rt::Extern::new(address_of_v8_Default_embedded_blob_data_size_);

#[cfg(feature = "unittests")]
pub static k_array: rt::ExternConst<[i8; 16384]> = rt::ExternConst::new(address_of_v8r_ecb62229be5677b2);

#[cfg(feature = "unittests")]
pub static test_data: rt::Extern<TestData> = rt::Extern::new(address_of_v8r_ea89a7687e07fea5);

pub static basic_filebuf_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE);

pub static basic_ifstream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE);

pub static basic_ofstream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE);

#[cfg(feature = "unittests")]
pub static __assoc_sub_state_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr17__assoc_sub_stateE);

pub static ios_base_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVNSt4__Cr8ios_baseE);

pub static basic_ios_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE);

pub static cin: rt::Extern<basic_istream> = rt::Extern::new(address_of__ZNSt4__Cr3cinE);

pub static cout: rt::Extern<basic_ostream> = rt::Extern::new(address_of__ZNSt4__Cr4coutE);

pub static cerr: rt::Extern<basic_ostream> = rt::Extern::new(address_of__ZNSt4__Cr4cerrE);

#[cfg(feature = "benchmarks")]
pub static clog: rt::Extern<basic_ostream> = rt::Extern::new(address_of__ZNSt4__Cr4clogE);

pub static basic_stringbuf_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

#[cfg(feature = "v8")]
pub static basic_istringstream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static basic_ostringstream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static basic_stringstream_vtt: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE);

pub static invalid_argument_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt16invalid_argument);

pub static length_error_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt12length_error);

pub static out_of_range_vtable: rt::Extern<rt::Table> = rt::Extern::new(address_of__ZTVSt12out_of_range);

pub static basic_streambuf_vtable: rt::Extern<rt::Table> =
    rt::Extern::new(address_of__ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE);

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

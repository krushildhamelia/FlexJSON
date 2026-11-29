use crate::fix_dict::{FixDictionary, FixFieldDef, FixLayoutItem, FixMessageDef};
use std::collections::HashMap;

const FIXT11_XML: &str = include_str!("../assets/FIXT11.xml");

fn field_def(tag: u32, name: &str, ftype: &str, enums: &[(&str, &str)]) -> FixFieldDef {
    let mut values = HashMap::new();
    for &(k, v) in enums {
        values.insert(k.to_string(), v.to_string());
    }
    FixFieldDef {
        tag,
        name: name.to_string(),
        field_type: ftype.to_string(),
        values,
        is_custom: false,
    }
}

fn lf(name: &str) -> FixLayoutItem {
    FixLayoutItem::Field {
        name: name.to_string(),
        required: false,
    }
}

fn lg(name: &str, items: Vec<FixLayoutItem>) -> FixLayoutItem {
    FixLayoutItem::Group {
        name: name.to_string(),
        required: false,
        items,
    }
}

fn lc(name: &str) -> FixLayoutItem {
    FixLayoutItem::Component {
        name: name.to_string(),
        required: false,
    }
}

fn build_baseline_fix_dict(
    id: &str,
    major: u32,
    minor: u32,
    service_pack: u32,
) -> FixDictionary {
    let mut fields = Vec::new();

    // Core Header / Session / Trailer & Common Order/Execution/MD/Quote/Alloc/Trade fields
    fields.extend([
        field_def(1, "Account", "STRING", &[]),
        field_def(6, "AvgPx", "PRICE", &[]),
        field_def(7, "BeginSeqNo", "SEQNUM", &[]),
        field_def(8, "BeginString", "STRING", &[]),
        field_def(9, "BodyLength", "LENGTH", &[]),
        field_def(10, "CheckSum", "STRING", &[]),
        field_def(11, "ClOrdID", "STRING", &[]),
        field_def(12, "Commission", "AMT", &[]),
        field_def(13, "CommType", "CHAR", &[("1", "PER_UNIT"), ("2", "PERCENT"), ("3", "ABSOLUTE")]),
        field_def(14, "CumQty", "QTY", &[]),
        field_def(15, "Currency", "CURRENCY", &[]),
        field_def(16, "EndSeqNo", "SEQNUM", &[]),
        field_def(17, "ExecID", "STRING", &[]),
        field_def(18, "ExecInst", "MULTIPLECHARVALUE", &[]),
        field_def(19, "ExecRefID", "STRING", &[]),
        field_def(20, "ExecTransType", "CHAR", &[("0", "NEW"), ("1", "CANCEL"), ("2", "CORRECT"), ("3", "STATUS")]),
        field_def(21, "HandlInst", "CHAR", &[("1", "AUTOMATED_EXECUTION_PRIVATE"), ("2", "AUTOMATED_EXECUTION_PUBLIC"), ("3", "MANUAL_ORDER")]),
        field_def(22, "SecurityIDSource", "STRING", &[("1", "CUSIP"), ("2", "SEDOL"), ("3", "QUIK"), ("4", "ISIN"), ("5", "RIC"), ("8", "EXCHANGE_SYMBOL"), ("9", "CONSOLIDATED_TAPE_ASSOCIATION")]),
        field_def(23, "IOIID", "STRING", &[]),
        field_def(27, "IOIQty", "STRING", &[]),
        field_def(28, "IOITransType", "CHAR", &[("N", "NEW"), ("C", "CANCEL"), ("R", "REPLACE")]),
        field_def(30, "LastMkt", "EXCHANGE", &[]),
        field_def(31, "LastPx", "PRICE", &[]),
        field_def(32, "LastQty", "QTY", &[]),
        field_def(33, "NoLinesOfText", "NUMINGROUP", &[]),
        field_def(34, "MsgSeqNum", "SEQNUM", &[]),
        field_def(35, "MsgType", "STRING", &[
            ("0", "HEARTBEAT"), ("1", "TEST_REQUEST"), ("2", "RESEND_REQUEST"),
            ("3", "REJECT"), ("4", "SEQUENCE_RESET"), ("5", "LOGOUT"),
            ("6", "IOI"), ("7", "ADVERTISEMENT"), ("8", "EXECUTION_REPORT"),
            ("9", "ORDER_CANCEL_REJECT"), ("A", "LOGON"), ("B", "NEWS"),
            ("C", "EMAIL"), ("D", "NEW_ORDER_SINGLE"), ("E", "NEW_ORDER_LIST"),
            ("F", "ORDER_CANCEL_REQUEST"), ("G", "ORDER_CANCEL_REPLACE_REQUEST"),
            ("H", "ORDER_STATUS_REQUEST"), ("J", "ALLOCATION_INSTRUCTION"),
            ("P", "ALLOCATION_INSTRUCTION_ACK"), ("Q", "DONT_KNOW_TRADE"),
            ("R", "QUOTE_REQUEST"), ("S", "QUOTE"), ("V", "MARKET_DATA_REQUEST"),
            ("W", "MARKET_DATA_SNAPSHOT_FULL_REFRESH"), ("X", "MARKET_DATA_INCREMENTAL_REFRESH"),
            ("Y", "MARKET_DATA_REQUEST_REJECT"), ("Z", "QUOTE_CANCEL"),
            ("AD", "TRADE_CAPTURE_REPORT_REQUEST"), ("AE", "TRADE_CAPTURE_REPORT"),
            ("AR", "TRADE_CAPTURE_REPORT_ACK"), ("AB", "NEW_ORDER_MULTILEG"),
            ("AC", "MULTILEG_ORDER_CANCEL_REPLACE"),
        ]),
        field_def(36, "NewSeqNo", "SEQNUM", &[]),
        field_def(37, "OrderID", "STRING", &[]),
        field_def(38, "OrderQty", "QTY", &[]),
        field_def(39, "OrdStatus", "CHAR", &[
            ("0", "NEW"), ("1", "PARTIALLY_FILLED"), ("2", "FILLED"),
            ("3", "DONE_FOR_DAY"), ("4", "CANCELED"), ("5", "REPLACED"),
            ("6", "PENDING_CANCEL"), ("7", "STOPPED"), ("8", "REJECTED"),
            ("9", "SUSPENDED"), ("A", "PENDING_NEW"), ("B", "CALCULATED"),
            ("C", "EXPIRED"), ("E", "PENDING_REPLACE"),
        ]),
        field_def(40, "OrdType", "CHAR", &[
            ("1", "MARKET"), ("2", "LIMIT"), ("3", "STOP"), ("4", "STOP_LIMIT"),
            ("5", "MARKET_ON_CLOSE"), ("P", "PEGGED"),
        ]),
        field_def(41, "OrigClOrdID", "STRING", &[]),
        field_def(43, "PossDupFlag", "BOOLEAN", &[("N", "NO"), ("Y", "YES")]),
        field_def(44, "Price", "PRICE", &[]),
        field_def(45, "RefSeqNum", "SEQNUM", &[]),
        field_def(48, "SecurityID", "STRING", &[]),
        field_def(49, "SenderCompID", "STRING", &[]),
        field_def(50, "SenderSubID", "STRING", &[]),
        field_def(52, "SendingTime", "UTCTIMESTAMP", &[]),
        field_def(53, "Quantity", "QTY", &[]),
        field_def(54, "Side", "CHAR", &[
            ("1", "BUY"), ("2", "SELL"), ("3", "BUY_MINUS"), ("4", "SELL_PLUS"),
            ("5", "SELL_SHORT"), ("6", "SELL_SHORT_EXEMPT"), ("7", "UNDISCLOSED"),
            ("8", "CROSS"), ("9", "CROSS_SHORT"),
        ]),
        field_def(55, "Symbol", "STRING", &[]),
        field_def(56, "TargetCompID", "STRING", &[]),
        field_def(57, "TargetSubID", "STRING", &[]),
        field_def(58, "Text", "STRING", &[]),
        field_def(59, "TimeInForce", "CHAR", &[
            ("0", "DAY"), ("1", "GOOD_TILL_CANCEL"), ("2", "AT_THE_OPENING"),
            ("3", "IMMEDIATE_OR_CANCEL"), ("4", "FILL_OR_KILL"), ("5", "GOOD_TILL_CROSSING"),
            ("6", "GOOD_TILL_DATE"), ("7", "AT_THE_CLOSE"),
        ]),
        field_def(60, "TransactTime", "UTCTIMESTAMP", &[]),
        field_def(63, "SettlType", "STRING", &[("0", "REGULAR"), ("1", "CASH"), ("2", "NEXT_DAY"), ("3", "T_PLUS_2"), ("4", "T_PLUS_3")]),
        field_def(64, "SettlDate", "LOCALMKTDATE", &[]),
        field_def(65, "SymbolSfx", "STRING", &[]),
        field_def(70, "AllocID", "STRING", &[]),
        field_def(71, "AllocTransType", "CHAR", &[("0", "NEW"), ("1", "REPLACE"), ("2", "CANCEL")]),
        field_def(73, "NoOrders", "NUMINGROUP", &[]),
        field_def(75, "TradeDate", "LOCALMKTDATE", &[]),
        field_def(78, "NoAllocs", "NUMINGROUP", &[]),
        field_def(79, "AllocAccount", "STRING", &[]),
        field_def(80, "AllocQty", "QTY", &[]),
        field_def(89, "Signature", "DATA", &[]),
        field_def(90, "SecureDataLen", "LENGTH", &[]),
        field_def(91, "SecureData", "DATA", &[]),
        field_def(93, "SignatureLength", "LENGTH", &[]),
        field_def(97, "PossResend", "BOOLEAN", &[("N", "NO"), ("Y", "YES")]),
        field_def(98, "EncryptMethod", "INT", &[("0", "NONE"), ("1", "PKCS"), ("2", "DES"), ("3", "PKCS_DES")]),
        field_def(99, "StopPx", "PRICE", &[]),
        field_def(100, "ExDestination", "EXCHANGE", &[]),
        field_def(102, "CxlRejReason", "INT", &[("0", "TOO_LATE_TO_CANCEL"), ("1", "UNKNOWN_ORDER"), ("2", "BROKER_EXCHANGE_OPTION")]),
        field_def(103, "OrdRejReason", "INT", &[("0", "BROKER_EXCHANGE_OPTION"), ("1", "UNKNOWN_SYMBOL"), ("2", "EXCHANGE_CLOSED"), ("3", "ORDER_EXCEEDS_LIMIT"), ("5", "UNKNOWN_ORDER")]),
        field_def(108, "HeartBtInt", "INT", &[]),
        field_def(110, "MinQty", "QTY", &[]),
        field_def(111, "MaxFloor", "QTY", &[]),
        field_def(112, "TestReqID", "STRING", &[]),
        field_def(115, "OnBehalfOfCompID", "STRING", &[]),
        field_def(116, "OnBehalfOfSubID", "STRING", &[]),
        field_def(117, "QuoteID", "STRING", &[]),
        field_def(120, "SettlCurrency", "CURRENCY", &[]),
        field_def(122, "OrigSendingTime", "UTCTIMESTAMP", &[]),
        field_def(123, "GapFillFlag", "BOOLEAN", &[("N", "NO"), ("Y", "YES")]),
        field_def(124, "NoExecs", "NUMINGROUP", &[]),
        field_def(126, "ExpireTime", "UTCTIMESTAMP", &[]),
        field_def(128, "DeliverToCompID", "STRING", &[]),
        field_def(129, "DeliverToSubID", "STRING", &[]),
        field_def(131, "QuoteReqID", "STRING", &[]),
        field_def(132, "BidPx", "PRICE", &[]),
        field_def(133, "OfferPx", "PRICE", &[]),
        field_def(134, "BidSize", "QTY", &[]),
        field_def(135, "OfferSize", "QTY", &[]),
        field_def(136, "NoMiscFees", "NUMINGROUP", &[]),
        field_def(137, "MiscFeeAmt", "AMT", &[]),
        field_def(138, "MiscFeeCurr", "CURRENCY", &[]),
        field_def(139, "MiscFeeType", "STRING", &[("1", "REGULATORY"), ("2", "TAX"), ("3", "LOCAL_COMMISSION"), ("4", "EXCHANGE_FEES")]),
        field_def(141, "ResetSeqNumFlag", "BOOLEAN", &[("N", "NO"), ("Y", "YES")]),
        field_def(142, "SenderLocationID", "STRING", &[]),
        field_def(143, "TargetLocationID", "STRING", &[]),
        field_def(146, "NoRelatedSym", "NUMINGROUP", &[]),
        field_def(150, "ExecType", "CHAR", &[
            ("0", "NEW"), ("3", "DONE_FOR_DAY"), ("4", "CANCELED"), ("5", "REPLACED"),
            ("6", "PENDING_CANCEL"), ("7", "STOPPED"), ("8", "REJECTED"),
            ("9", "SUSPENDED"), ("A", "PENDING_NEW"), ("C", "EXPIRED"),
            ("D", "RESTATED"), ("E", "PENDING_REPLACE"), ("F", "TRADE"),
            ("G", "TRADE_CORRECT"), ("H", "TRADE_CANCEL"), ("I", "ORDER_STATUS"),
        ]),
        field_def(151, "LeavesQty", "QTY", &[]),
        field_def(152, "CashOrderQty", "QTY", &[]),
        field_def(154, "AllocNetMoney", "AMT", &[]),
        field_def(167, "SecurityType", "STRING", &[("CS", "COMMON_STOCK"), ("FUT", "FUTURE"), ("OPT", "OPTION"), ("FXSPOT", "FX_SPOT"), ("CORP", "CORPORATE_BOND"), ("GOVT", "US_TREASURY")]),
        field_def(198, "SecondaryOrderID", "STRING", &[]),
        field_def(200, "MaturityMonthYear", "MONTHYEAR", &[]),
        field_def(201, "PutOrCall", "INT", &[("0", "PUT"), ("1", "CALL")]),
        field_def(202, "StrikePrice", "PRICE", &[]),
        field_def(207, "SecurityExchange", "EXCHANGE", &[]),
        field_def(212, "XmlDataLen", "LENGTH", &[]),
        field_def(213, "XmlData", "DATA", &[]),
        field_def(215, "NoRoutingIDs", "NUMINGROUP", &[]),
        field_def(216, "RoutingType", "INT", &[]),
        field_def(217, "RoutingID", "STRING", &[]),
        field_def(232, "NoStipulations", "NUMINGROUP", &[]),
        field_def(233, "StipulationType", "STRING", &[]),
        field_def(234, "StipulationValue", "STRING", &[]),
        field_def(262, "MDReqID", "STRING", &[]),
        field_def(263, "SubscriptionRequestType", "CHAR", &[("0", "SNAPSHOT"), ("1", "SNAPSHOT_PLUS_UPDATES"), ("2", "DISABLE_PREVIOUS_SNAPSHOT_PLUS_UPDATE")]),
        field_def(264, "MarketDepth", "INT", &[]),
        field_def(267, "NoMDEntryTypes", "NUMINGROUP", &[]),
        field_def(268, "NoMDEntries", "NUMINGROUP", &[]),
        field_def(269, "MDEntryType", "CHAR", &[("0", "BID"), ("1", "OFFER"), ("2", "TRADE"), ("3", "INDEX_VALUE"), ("4", "OPENING_PRICE"), ("5", "CLOSING_PRICE")]),
        field_def(270, "MDEntryPx", "PRICE", &[]),
        field_def(271, "MDEntrySize", "QTY", &[]),
        field_def(272, "MDEntryDate", "UTCDATEONLY", &[]),
        field_def(273, "MDEntryTime", "UTCTIMEONLY", &[]),
        field_def(278, "MDEntryID", "STRING", &[]),
        field_def(279, "MDUpdateAction", "CHAR", &[("0", "NEW"), ("1", "CHANGE"), ("2", "DELETE")]),
        field_def(295, "NoQuoteEntries", "NUMINGROUP", &[]),
        field_def(296, "NoQuoteSets", "NUMINGROUP", &[]),
        field_def(299, "QuoteEntryID", "STRING", &[]),
        field_def(302, "QuoteSetID", "STRING", &[]),
        field_def(320, "SecurityReqID", "STRING", &[]),
        field_def(322, "SecurityResponseID", "STRING", &[]),
        field_def(347, "MessageEncoding", "STRING", &[]),
        field_def(354, "EncodedTextLen", "LENGTH", &[]),
        field_def(355, "EncodedText", "DATA", &[]),
        field_def(369, "LastMsgSeqNumProcessed", "SEQNUM", &[]),
        field_def(371, "RefTagID", "INT", &[]),
        field_def(372, "RefMsgType", "STRING", &[]),
        field_def(373, "SessionRejectReason", "INT", &[("0", "INVALID_TAG_NUMBER"), ("1", "REQUIRED_TAG_MISSING"), ("5", "VALUE_IS_INCORRECT"), ("99", "OTHER")]),
        field_def(382, "NoContraBrokers", "NUMINGROUP", &[]),
        field_def(375, "ContraBroker", "STRING", &[]),
        field_def(383, "MaxMessageSize", "LENGTH", &[]),
        field_def(384, "NoMsgTypes", "NUMINGROUP", &[]),
        field_def(385, "MsgDirection", "CHAR", &[("S", "SEND"), ("R", "RECEIVE")]),
        field_def(423, "PriceType", "INT", &[("1", "PERCENTAGE"), ("2", "PER_UNIT"), ("3", "FIXED_AMOUNT"), ("9", "YIELD")]),
        field_def(434, "CxlRejResponseTo", "CHAR", &[("1", "ORDER_CANCEL_REQUEST"), ("2", "ORDER_CANCEL_REPLACE_REQUEST")]),
        field_def(447, "PartyIDSource", "CHAR", &[("B", "BIC"), ("C", "GENERALLY_ACCEPTED_MARKET_PARTICIPANT_ID"), ("D", "PROPRIETARY_CUSTOM_CODE"), ("E", "ISO_COUNTRY_CODE"), ("H", "CSD_PARTICIPANT_MEMBER_CODE")]),
        field_def(448, "PartyID", "STRING", &[]),
        field_def(452, "PartyRole", "INT", &[
            ("1", "EXECUTING_FIRM"), ("2", "BROKER_OF_CREDIT"), ("3", "CLIENT_ID"),
            ("4", "CLEARING_FIRM"), ("5", "INVESTOR_ID"), ("11", "ORDER_ORIGINATION_TRADER"),
            ("12", "EXECUTING_TRADER"), ("13", "ORDER_ORIGINATION_FIRM"), ("17", "CONTRA_FIRM"),
            ("24", "CUSTOMER_ACCOUNT"), ("35", "LIQUIDITY_PROVIDER"),
        ]),
        field_def(453, "NoPartyIDs", "NUMINGROUP", &[]),
        field_def(454, "NoSecurityAltID", "NUMINGROUP", &[]),
        field_def(455, "SecurityAltID", "STRING", &[]),
        field_def(456, "SecurityAltIDSource", "STRING", &[]),
        field_def(461, "CFICode", "STRING", &[]),
        field_def(487, "TradeReportTransType", "INT", &[("0", "NEW"), ("1", "CANCEL"), ("2", "REPLACE")]),
        field_def(518, "NoContAmts", "NUMINGROUP", &[]),
        field_def(519, "ContAmtType", "INT", &[]),
        field_def(520, "ContAmtValue", "FLOAT", &[]),
        field_def(523, "PartySubID", "STRING", &[]),
        field_def(524, "NestedPartyID", "STRING", &[]),
        field_def(525, "NestedPartyIDSource", "CHAR", &[]),
        field_def(527, "SecondaryExecID", "STRING", &[]),
        field_def(534, "NoAffectedOrders", "NUMINGROUP", &[]),
        field_def(538, "NestedPartyRole", "INT", &[]),
        field_def(539, "NoNestedPartyIDs", "NUMINGROUP", &[]),
        field_def(541, "MaturityDate", "LOCALMKTDATE", &[]),
        field_def(552, "NoSides", "NUMINGROUP", &[]),
        field_def(553, "Username", "STRING", &[]),
        field_def(554, "Password", "STRING", &[]),
        field_def(555, "NoLegs", "NUMINGROUP", &[]),
        field_def(564, "LegPositionEffect", "CHAR", &[]),
        field_def(566, "LegPrice", "PRICE", &[]),
        field_def(568, "TradeRequestID", "STRING", &[]),
        field_def(571, "TradeReportID", "STRING", &[]),
        field_def(581, "AccountType", "INT", &[]),
        field_def(587, "LegSettlType", "CHAR", &[]),
        field_def(588, "LegSettlDate", "LOCALMKTDATE", &[]),
        field_def(600, "LegSymbol", "STRING", &[]),
        field_def(602, "LegSecurityID", "STRING", &[]),
        field_def(603, "LegSecurityIDSource", "STRING", &[]),
        field_def(604, "NoLegSecurityAltID", "NUMINGROUP", &[]),
        field_def(605, "LegSecurityAltID", "STRING", &[]),
        field_def(606, "LegSecurityAltIDSource", "STRING", &[]),
        field_def(623, "LegRatioQty", "FLOAT", &[]),
        field_def(624, "LegSide", "CHAR", &[("1", "BUY"), ("2", "SELL")]),
        field_def(627, "NoHops", "NUMINGROUP", &[]),
        field_def(628, "HopCompID", "STRING", &[]),
        field_def(629, "HopSendingTime", "UTCTIMESTAMP", &[]),
        field_def(630, "HopRefID", "SEQNUM", &[]),
        field_def(637, "LegLastPx", "PRICE", &[]),
        field_def(654, "LegRefID", "STRING", &[]),
        field_def(687, "LegQty", "QTY", &[]),
        field_def(711, "NoUnderlyings", "NUMINGROUP", &[]),
        field_def(768, "NoTrdRegTimestamps", "NUMINGROUP", &[]),
        field_def(769, "TrdRegTimestamp", "UTCTIMESTAMP", &[]),
        field_def(770, "TrdRegTimestampType", "INT", &[]),
        field_def(789, "NextExpectedMsgSeqNum", "SEQNUM", &[]),
        field_def(802, "NoPartySubIDs", "NUMINGROUP", &[]),
        field_def(803, "PartySubIDType", "INT", &[("1", "FIRM"), ("2", "PERSON"), ("4", "APPLICATION"), ("5", "FULL_LEGAL_NAME_OF_FIRM")]),
        field_def(804, "NoNestedPartySubIDs", "NUMINGROUP", &[]),
        field_def(805, "NestedPartySubIDType", "INT", &[]),
        field_def(864, "NoEvents", "NUMINGROUP", &[]),
        field_def(865, "EventType", "INT", &[]),
        field_def(866, "EventDate", "LOCALMKTDATE", &[]),
        field_def(867, "EventPx", "PRICE", &[]),
        field_def(868, "EventText", "STRING", &[]),
        field_def(880, "TrdMatchID", "STRING", &[]),
        field_def(912, "LastRptRequested", "BOOLEAN", &[]),
        field_def(947, "StrikeCurrency", "CURRENCY", &[]),
        field_def(1003, "TradeID", "STRING", &[]),
        field_def(1057, "AggressorIndicator", "BOOLEAN", &[("N", "PASSIVE"), ("Y", "AGGRESSIVE")]),
        field_def(1128, "ApplVerID", "STRING", &[
            ("2", "FIX40"), ("3", "FIX41"), ("4", "FIX42"), ("5", "FIX43"),
            ("6", "FIX44"), ("7", "FIX50"), ("8", "FIX50_SP1"), ("9", "FIX50_SP2"),
        ]),
        field_def(1129, "CstmApplVerID", "STRING", &[]),
        field_def(1137, "DefaultApplVerID", "STRING", &[]),
        field_def(1156, "ApplExtID", "INT", &[]),
    ]);

    let mut fields_by_tag = HashMap::new();
    let mut fields_by_name = HashMap::new();
    for f in fields {
        fields_by_name.insert(f.name.clone(), f.tag);
        fields_by_tag.insert(f.tag, f);
    }

    let mut components = HashMap::new();
    components.insert(
        "Parties".to_string(),
        vec![lg(
            "NoPartyIDs",
            vec![
                lf("PartyID"),
                lf("PartyIDSource"),
                lf("PartyRole"),
                lc("PtysSubGrp"),
            ],
        )],
    );
    components.insert(
        "PtysSubGrp".to_string(),
        vec![lg("NoPartySubIDs", vec![lf("PartySubID"), lf("PartySubIDType")])],
    );
    components.insert(
        "NestedParties".to_string(),
        vec![lg(
            "NoNestedPartyIDs",
            vec![
                lf("NestedPartyID"),
                lf("NestedPartyIDSource"),
                lf("NestedPartyRole"),
                lg("NoNestedPartySubIDs", vec![lf("NestedPartySubIDType")]),
            ],
        )],
    );
    components.insert(
        "Instrument".to_string(),
        vec![
            lf("Symbol"),
            lf("SymbolSfx"),
            lf("SecurityID"),
            lf("SecurityIDSource"),
            lg("NoSecurityAltID", vec![lf("SecurityAltID"), lf("SecurityAltIDSource")]),
            lf("SecurityType"),
            lf("MaturityMonthYear"),
            lf("MaturityDate"),
            lf("PutOrCall"),
            lf("StrikePrice"),
            lf("StrikeCurrency"),
            lf("SecurityExchange"),
            lf("CFICode"),
            lg("NoEvents", vec![lf("EventType"), lf("EventDate"), lf("EventPx"), lf("EventText")]),
        ],
    );
    components.insert(
        "InstrumentLeg".to_string(),
        vec![
            lf("LegSymbol"),
            lf("LegSecurityID"),
            lf("LegSecurityIDSource"),
            lg("NoLegSecurityAltID", vec![lf("LegSecurityAltID"), lf("LegSecurityAltIDSource")]),
            lf("LegRatioQty"),
            lf("LegSide"),
        ],
    );
    components.insert(
        "LegOrdGrp".to_string(),
        vec![lg(
            "NoLegs",
            vec![
                lc("InstrumentLeg"),
                lf("LegQty"),
                lf("LegPrice"),
                lf("LegSettlType"),
                lf("LegSettlDate"),
                lf("LegRefID"),
                lf("LegLastPx"),
                lc("NestedParties"),
            ],
        )],
    );
    components.insert(
        "AllocGrp".to_string(),
        vec![lg(
            "NoAllocs",
            vec![
                lf("AllocAccount"),
                lf("AllocQty"),
                lf("AllocNetMoney"),
                lc("NestedParties"),
            ],
        )],
    );
    components.insert(
        "Stipulations".to_string(),
        vec![lg("NoStipulations", vec![lf("StipulationType"), lf("StipulationValue")])],
    );
    components.insert(
        "MiscFeesGrp".to_string(),
        vec![lg(
            "NoMiscFees",
            vec![lf("MiscFeeAmt"), lf("MiscFeeCurr"), lf("MiscFeeType")],
        )],
    );
    components.insert(
        "TrdRegTimestamps".to_string(),
        vec![lg(
            "NoTrdRegTimestamps",
            vec![lf("TrdRegTimestamp"), lf("TrdRegTimestampType")],
        )],
    );

    let header = vec![
        lf("BeginString"),
        lf("BodyLength"),
        lf("MsgType"),
        lf("ApplVerID"),
        lf("SenderCompID"),
        lf("TargetCompID"),
        lf("OnBehalfOfCompID"),
        lf("DeliverToCompID"),
        lf("MsgSeqNum"),
        lf("SenderSubID"),
        lf("SenderLocationID"),
        lf("TargetSubID"),
        lf("TargetLocationID"),
        lf("PossDupFlag"),
        lf("PossResend"),
        lf("SendingTime"),
        lf("OrigSendingTime"),
        lg("NoHops", vec![lf("HopCompID"), lf("HopSendingTime"), lf("HopRefID")]),
    ];

    let trailer = vec![lf("SignatureLength"), lf("Signature"), lf("CheckSum")];

    let mut messages = HashMap::new();
    let msg_defs = [
        ("0", "Heartbeat", "admin", vec![lf("TestReqID")]),
        ("1", "TestRequest", "admin", vec![lf("TestReqID")]),
        ("2", "ResendRequest", "admin", vec![lf("BeginSeqNo"), lf("EndSeqNo")]),
        ("3", "Reject", "admin", vec![lf("RefSeqNum"), lf("RefTagID"), lf("RefMsgType"), lf("SessionRejectReason"), lf("Text")]),
        ("4", "SequenceReset", "admin", vec![lf("GapFillFlag"), lf("NewSeqNo")]),
        ("5", "Logout", "admin", vec![lf("Text")]),
        ("A", "Logon", "admin", vec![
            lf("EncryptMethod"), lf("HeartBtInt"), lf("ResetSeqNumFlag"), lf("Username"), lf("Password"),
            lg("NoMsgTypes", vec![lf("RefMsgType"), lf("MsgDirection")]),
        ]),
        ("D", "NewOrderSingle", "app", vec![
            lf("ClOrdID"), lc("Parties"), lf("Account"), lf("HandlInst"),
            lc("Instrument"), lf("Side"), lf("TransactTime"), lf("OrderQty"),
            lf("OrdType"), lf("Price"), lf("StopPx"), lf("Currency"), lf("TimeInForce"),
            lc("AllocGrp"), lc("Stipulations"), lf("Text"),
        ]),
        ("F", "OrderCancelRequest", "app", vec![
            lf("OrigClOrdID"), lf("OrderID"), lf("ClOrdID"), lc("Parties"),
            lc("Instrument"), lf("Side"), lf("TransactTime"), lf("OrderQty"), lf("Text"),
        ]),
        ("G", "OrderCancelReplaceRequest", "app", vec![
            lf("OrigClOrdID"), lf("OrderID"), lf("ClOrdID"), lc("Parties"),
            lc("Instrument"), lf("Side"), lf("TransactTime"), lf("OrderQty"),
            lf("OrdType"), lf("Price"), lf("TimeInForce"), lf("Text"),
        ]),
        ("8", "ExecutionReport", "app", vec![
            lf("OrderID"), lf("SecondaryOrderID"), lf("ClOrdID"), lf("OrigClOrdID"),
            lc("Parties"), lf("ExecID"), lf("ExecType"), lf("OrdStatus"), lf("OrdRejReason"),
            lc("Instrument"), lf("Side"), lf("OrderQty"), lf("OrdType"), lf("Price"),
            lf("LastQty"), lf("LastPx"), lf("LeavesQty"), lf("CumQty"), lf("AvgPx"),
            lf("Currency"), lf("TimeInForce"), lf("TransactTime"), lf("TradeDate"),
            lc("AllocGrp"), lc("MiscFeesGrp"), lc("LegOrdGrp"), lf("Text"),
        ]),
        ("9", "OrderCancelReject", "app", vec![
            lf("OrderID"), lf("ClOrdID"), lf("OrigClOrdID"), lf("OrdStatus"),
            lf("CxlRejResponseTo"), lf("CxlRejReason"), lf("Text"),
        ]),
        ("W", "MarketDataSnapshotFullRefresh", "app", vec![
            lf("MDReqID"), lc("Instrument"),
            lg("NoMDEntries", vec![
                lf("MDEntryType"), lf("MDEntryPx"), lf("Currency"), lf("MDEntrySize"),
                lf("MDEntryDate"), lf("MDEntryTime"), lf("MDEntryID"), lc("Parties"),
            ]),
        ]),
        ("X", "MarketDataIncrementalRefresh", "app", vec![
            lf("MDReqID"),
            lg("NoMDEntries", vec![
                lf("MDUpdateAction"), lf("MDEntryType"), lf("MDEntryID"),
                lc("Instrument"), lf("MDEntryPx"), lf("Currency"), lf("MDEntrySize"),
                lf("MDEntryDate"), lf("MDEntryTime"), lc("Parties"),
            ]),
        ]),
        ("V", "MarketDataRequest", "app", vec![
            lf("MDReqID"), lf("SubscriptionRequestType"), lf("MarketDepth"),
            lg("NoMDEntryTypes", vec![lf("MDEntryType")]),
            lg("NoRelatedSym", vec![lc("Instrument")]),
        ]),
        ("S", "Quote", "app", vec![
            lf("QuoteReqID"), lf("QuoteID"), lc("Parties"), lc("Instrument"),
            lf("BidPx"), lf("OfferPx"), lf("BidSize"), lf("OfferSize"),
            lc("LegOrdGrp"), lf("Currency"), lf("Text"),
        ]),
        ("J", "AllocationInstruction", "app", vec![
            lf("AllocID"), lf("AllocTransType"),
            lg("NoOrders", vec![lf("ClOrdID"), lf("OrderID")]),
            lg("NoExecs", vec![lf("LastQty"), lf("ExecID"), lf("LastPx")]),
            lc("Instrument"), lf("Side"), lf("Quantity"), lf("TradeDate"),
            lc("Parties"), lc("AllocGrp"), lc("MiscFeesGrp"),
        ]),
        ("AE", "TradeCaptureReport", "app", vec![
            lf("TradeReportID"), lf("TradeReportTransType"), lf("TradeID"),
            lf("ExecID"), lc("Instrument"), lf("LastQty"), lf("LastPx"),
            lf("TradeDate"), lf("TransactTime"), lc("TrdRegTimestamps"),
            lc("LegOrdGrp"),
            lg("NoSides", vec![
                lf("Side"), lf("OrderID"), lf("ClOrdID"), lc("Parties"),
                lf("Account"), lf("Currency"), lc("AllocGrp"), lc("MiscFeesGrp"),
            ]),
        ]),
        ("AB", "NewOrderMultileg", "app", vec![
            lf("ClOrdID"), lc("Parties"), lf("Account"), lc("Instrument"),
            lf("Side"), lf("TransactTime"), lf("OrderQty"), lf("OrdType"),
            lf("Price"), lc("LegOrdGrp"), lf("Text"),
        ]),
    ];

    for (mt, name, cat, items) in msg_defs {
        messages.insert(
            mt.to_string(),
            FixMessageDef {
                name: name.to_string(),
                msg_type: mt.to_string(),
                msg_cat: cat.to_string(),
                items,
            },
        );
    }

    FixDictionary {
        id: id.to_string(),
        fix_type: "FIX".to_string(),
        major,
        minor,
        service_pack,
        source: "builtin".to_string(),
        fields_by_tag,
        fields_by_name,
        header,
        trailer,
        messages,
        components,
    }
}

pub fn build_builtin_dictionaries() -> HashMap<String, FixDictionary> {
    let mut map = HashMap::new();

    if let Ok(mut fixt) = FixDictionary::from_quickfix_xml(FIXT11_XML) {
        fixt.source = "builtin".to_string();
        map.insert("FIXT.1.1".to_string(), fixt);
    }

    for (id, maj, min, sp) in [
        ("FIX.4.0", 4, 0, 0),
        ("FIX.4.1", 4, 1, 0),
        ("FIX.4.2", 4, 2, 0),
        ("FIX.4.3", 4, 3, 0),
        ("FIX.4.4", 4, 4, 0),
        ("FIX.5.0", 5, 0, 0),
        ("FIX.5.0SP1", 5, 0, 1),
        ("FIX.5.0SP2", 5, 0, 2),
    ] {
        map.insert(id.to_string(), build_baseline_fix_dict(id, maj, min, sp));
    }

    map
}

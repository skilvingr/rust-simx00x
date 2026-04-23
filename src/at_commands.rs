// ############################################### GENERAL ###############################################
pub const AT: &str = "AT";

pub const ENABLE_GSM_CHARSET: &str = "AT+CSCS=\"GSM\"";
pub const CHECK_REGISTERED: &str = "AT+CREG?";
pub const ENABLE_CREG: &str = "AT+CREG=1";
pub const GET_SIGNAL_STRENGTH: &str = "AT+CSQ";
pub const ENABLE_CME_ERROR_VERBOSE: &str = "AT+CMEE=2";
pub const DISABLE_ECHO: &str = "ATE0";

// ############################################### CALL ###############################################
pub const ANSWER_CALL: &str = "ATA";
pub const HANG_UP_CALL: &str = "ATH";
pub const LIST_CURRENT_CALLS: &str = "AT+CLCC";
pub const ENABLE_CLI: &str = "AT+CLIP=1";
pub const SETUP_OUTGOING_CALL: &str = "ATD";

// ############################################### PIN ###############################################
pub const CHECK_PIN_PROTECTED: &str = "AT+CPIN?";
pub const ENTER_PIN: &str = "AT+CPIN=\"";

// ############################################### SMS ###############################################
pub const LIST_ALL_MESSAGES: &str = "AT+CMGL=\"ALL\"";
pub const DELETE_MESSAGE: &str = "AT+CMGD=";
pub const SET_TEXT_MODE: &str = "AT+CMGF=1";
pub const BEGIN_SEND_MESSAGE: &str = "AT+CMGS=\"";

// ############################################### USSD ###############################################
pub const BEGIN_SEND_USSD: &str = "AT+CUSD=1, \"";

// ############################################### SEND ###############################################
pub const CTRL_Z: u8 = 0x1A;

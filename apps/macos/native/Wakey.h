// The input must be UTF-8 and NUL-terminated. Copy the returned string
// before making the next call on this thread. Rust owns the buffer.
const char * _Nonnull wakey_request(const char * _Nonnull request);

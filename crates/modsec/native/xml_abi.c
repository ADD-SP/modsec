#include <libxml/xpath.h>

/* Silence diagnostics for one XPath context without changing global handlers. */
static void modsec_xpath_ignore_error(void *user_data, xmlErrorPtr error) {
    (void)user_data;
    (void)error;
}

void modsec_xpath_silence(xmlXPathContextPtr context) {
    context->error = modsec_xpath_ignore_error;
}

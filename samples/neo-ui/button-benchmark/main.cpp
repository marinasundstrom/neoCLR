#include "button-cost.h"
extern "C" int button_measure(int32_t (*)(int32_t,int32_t,int32_t), void (*)(int32_t,int32_t));
int main() { return button_measure(button_input, button_paint); }

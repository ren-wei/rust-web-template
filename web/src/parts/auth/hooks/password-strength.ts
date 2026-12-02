export function getPasswordStrength(password: string) {
    if (!password) return { text: "", color: "", value: 0 };
    let strength = 0;
    if (password.length >= 8) strength++;
    if (/[a-z]/.test(password) && /[A-Z]/.test(password)) strength++;
    if (/\d/.test(password)) strength++;
    if (/[^a-zA-Z0-9]/.test(password)) strength++;

    return {
        value: strength,
        text: passwordStrengthText(strength),
        color: passwordStrengthColor(strength),
    };
}

const passwordStrengthText = (strength: number) => {
    if (strength === 0) return "";
    if (strength === 1) return "弱";
    if (strength === 2) return "中等";
    if (strength === 3) return "强";
    return "非常强";
};

const passwordStrengthColor = (strength: number) => {
    if (strength <= 1) return "bg-red-500";
    if (strength === 2) return "bg-yellow-500";
    if (strength === 3) return "bg-blue-500";
    return "bg-green-500";
};

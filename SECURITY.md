# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take the security of KillerPort seriously. If you discover a security vulnerability, please follow these steps:

### Do NOT

- ❌ Open a public GitHub issue
- ❌ Discuss the vulnerability publicly before it's fixed

### Do

1. **Email the maintainers** with details about the vulnerability
2. **Include the following information**:

   - Type of vulnerability (e.g., privilege escalation, code injection)
   - Steps to reproduce the issue
   - Potential impact
   - Any suggested fixes (if you have them)

3. **Wait for a response** - We aim to respond within 48 hours

### What to Expect

1. **Acknowledgment**: We'll confirm receipt of your report
2. **Investigation**: We'll investigate the vulnerability
3. **Fix Development**: We'll develop a fix if the vulnerability is confirmed
4. **Release**: We'll release a patched version
5. **Disclosure**: After the fix is released, we'll publicly acknowledge the issue and credit you (if desired)

## Security Best Practices for Users

### Running as Administrator

KillerPort may require Administrator privileges to:

- Kill processes owned by other users
- Access protected system information

**Recommendation**: Only run as Administrator when necessary. For most development use cases, standard user privileges are sufficient.

### Network Security

KillerPort displays information about open ports. Be aware that:

- Ports marked as "dangerous" may expose your system to attacks
- Review and close unnecessary open ports
- Use firewalls to restrict access to sensitive ports

### Podman/Container Security

When using container management features:

- Ensure your container engine is properly configured
- Review container port mappings before starting containers
- Keep container images up to date

## Security Features in KillerPort

### Protected Processes

KillerPort prevents killing critical system processes:

- **PID 0**: System Idle Process
- **PID 4**: Windows System Kernel

Attempting to kill these will show a warning and be blocked.

### Danger Level Classification

Ports are classified by risk level:

| Level       | Description                    | Examples                                 |
| ----------- | ------------------------------ | ---------------------------------------- |
| 🔴 Critical | Extremely dangerous if exposed | Telnet (23), FTP (21), Docker API (2375) |
| 🟠 Warning  | High risk, requires attention  | SSH (22), RDP (3389), databases          |
| 🟡 Caution  | Monitor recommended            | SMTP (25), HTTP (80)                     |
| 🟢 Safe     | Normal operation               | Development ports                        |

### Security Recommendations

KillerPort provides security recommendations for dangerous ports. These should be reviewed and implemented where applicable.

## Acknowledgments

We would like to thank the following individuals for responsibly disclosing security issues:

_No reports yet - be the first!_

---

Thank you for helping keep KillerPort secure! 🛡️

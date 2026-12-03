<h1 align="center">Beyondtrust Remote Support - Enterprise Remote Access and Helpdesk Tool on Windows 10/11</h1>

<p align="center"><i>Beyondtrust Remote Support is a remote access and support platform for IT helpdesk and field support teams. It lets a technician view and control a user's Windows desktop, transfer files, and record sessions from a single console. Organizations that run managed fleets or support off-site staff tend to reach for it when built-in Windows tools are not enough.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ff8c00?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Beyondtrust Remote Support on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ralphgomes1991.github.io/beyondtrust-remote-support/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Beyondtrust Remote Support

Beyondtrust Remote Support is an enterprise remote access and support platform made by BeyondTrust. Unlike consumer screen-sharing apps that focus on casual meetings, it is built around helpdesk workflows: technicians connect to machines, take control, move files, and keep a record of what happened, all from a central management console. That combination of remote control, unattended access, file transfer, and session recording in one product is what separates it from generic remote desktop utilities.

It was designed for IT teams that support Windows 10 and 11 desktops, laptops, servers, and field devices across an organization. On a technician's machine it typically sits alongside ticketing systems, endpoint management tools, and password vaults, acting as the hands-on layer when a problem needs to be seen and fixed directly. It handles live support sessions, scheduled unattended connections to machines that must be reachable without a user present, file pushes to remote endpoints, and recorded session archives for audit and training.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | 5 Mbps symmetric connection | 20 Mbps symmetric, low-latency link |
| Storage | 500 MB for the client | 2 GB free for logs and recordings |
| Session role | Standard user for attended sessions | Administrative rights for unattended access |

## What It Does

* Connects a technician to a remote Windows desktop for live viewing and full keyboard and mouse control.
* Establishes unattended sessions to machines that need support without someone present to approve the connection.
* Transfers files between the technician's computer and the remote endpoint during or outside a session.
* Records support sessions to video or log files that can be replayed later for review.
* Runs scripts and command-line actions on the remote machine from within an active session.
* Manages jump groups, permissions, and access policies from a central console.
* Logs connection history and session metadata so administrators can audit who reached which machine and when.

## Why It's Useful

When an employee at a branch office cannot open a business application, describing the error over the phone rarely gets to the fix quickly. A remote control session lets the technician see the screen directly, click through the same dialogs the user sees, and resolve the problem in minutes instead of scheduling a site visit.

Many machines need attention when nobody is sitting in front of them: a server that stopped responding overnight, a kiosk that needs a patch, a laptop left at a desk over the weekend. Unattended access means the technician can connect on their own schedule, transfer the needed files, and close the session without waiting for a user to be available.

Compliance and internal audit teams often need proof of what was done during a support call. Session recording captures the actual desktop activity, which is far more useful than a technician's written summary when something has to be reviewed after the fact. File transfer and remote scripting during a session also remove the awkward back-and-forth of emailing installers or walking a user through commands.

## Getting Started

1. Download the Beyondtrust Remote Support client installer from your organization's support portal and run it on the Windows machine.
2. Launch the client and enter the site URL or connection code your IT administrator provided.
3. Sign in with your technician credentials and complete any multi-factor prompt.
4. Open the session queue or enter a user's connection code to start your first attended session.
5. Confirm the connection by checking that the remote desktop appears and that file transfer and recording indicators are active.

## Common Tasks

**Start an attended support session.** Ask the user to open the client and read you their connection code, then enter that code in your console and select Start Session. The user sees a prompt to allow control, and once accepted their desktop appears in your window.

**Set up unattended access to a server.** Open the endpoint's Jump configuration in the management console, assign it to the correct jump group, and deploy the access client to the machine. The endpoint then appears in your list and can be connected to without a user present.

**Push a file during a session.** Use the File Transfer panel inside an active session to browse to the local file and choose the destination path on the remote machine. The transfer runs within the session and is captured in the session log.

**Review a recorded session.** Open the Recording section of the console, filter by date or technician, and select the session to replay it. Playback shows the desktop activity alongside the timestamp and connected parties.

## FAQ

### Can I connect to a machine that is locked or at the login screen?

Yes, provided unattended access has been configured and the endpoint is online. The client can present the Windows logon screen and allow the technician to authenticate or use stored credentials, which is why unattended access is usually restricted to administrators.

### Does the remote user see that a session is active?

Attended sessions show an on-screen indicator and the user must approve control before it begins. Depending on policy, unattended sessions may show a notification banner or run silently, and administrators can set which behavior applies to each jump group.

### What happens to session recordings?

Recordings are stored according to the retention policy set in the management console, typically on the appliance or a configured storage location. Administrators can search, replay, export, or delete them, and access to the recording library is controlled by role permissions.

### Can technicians reach machines outside the corporate network?

Yes, endpoints connect outbound to the Beyondtrust site rather than requiring inbound firewall rules. That lets laptops and field devices reachable over the internet be supported the same way as office desktops, subject to the access policies your administrator configures.

## Notes

Beyondtrust Remote Support is a commercial product of BeyondTrust Corporation. Windows is a trademark of Microsoft Corporation. Feature availability and system requirements depend on the licensed edition and the configuration of your organization's deployment.
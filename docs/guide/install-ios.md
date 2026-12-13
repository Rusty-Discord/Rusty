# Install on iOS

iOS apps can only be sideloaded, so Rusty comes as an IPA you sign and install yourself. No jailbreak is needed.

## Get the IPA

Download the latest **Rusty IPA** from the IPA channel of Rusty's Discord server. It is the only official source: there is no IPA on GitHub, and Rusty's **Get** button on iOS opens that channel.

The IPA is Discord's iOS app with Rusty's loader (`libphoenix.dylib`), Rusty's icon and name, and the patches that open Phoenix (see [Patcher](../core/patcher.md)).

## Sideload

Use any signer:

- **AltStore** or **SideStore**: install the IPA from the app's My Apps tab. They refresh the signature in the background (SideStore without a computer).
- **Sideloadly** (computer): drag the IPA in and sign it with your Apple ID.
- **KravaSigner** or another certificate-based signer.

With a free Apple ID, the signature lasts **7 days**: refresh it in AltStore or SideStore, or sign and install again before it expires. A paid developer account or a signing certificate lasts longer.

## First start

Open **Rusty**. It boots straight into Phoenix: Rusty points Discord's launch setting at the Phoenix engine before Discord reads it, and clears Discord's count of failed Phoenix launches. Log in, then go to **Settings > Rusty**.

If you see Discord's "Try Phoenix early with Nitro" or "Get Nitro" screen instead, see [Common issues](troubleshooting.md#ios-get-nitro-screen-and-no-rusty-category).

## Updating

Install each new IPA **over the old one**, with the same signer and Apple ID: your login and plugins stay. If iOS refuses, the old app was signed with another certificate or bundle id; delete it and install fresh (you'll log in again). See [Updating Rusty](updating.md).

## Keeping the official Discord

Whether you can keep both depends on your signer: one that changes the bundle id installs Rusty next to Discord.

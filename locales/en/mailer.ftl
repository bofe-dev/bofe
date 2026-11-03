-hello = Hello
-if-you-recognize-this-action = If you recognize this action, you can ignore this message.
-welcome-to-bofe = Welcome to Bofe!

new-confirmation-email-body =
    {-hello} @{$username},

    Use this code to {$action ->
        [reset_password] reset your password
        [verify_email] confirm your email
        [veify_login] confirm your login
        *[other] {$action}
    }:

    {$code}

    If you don’t recognize this action, you can ignore this message.

new-confirmation-email-subject = Confirmation code

new-password-email-body =
    {-hello} @{$username},

    Your new password is:

    {$password}

    Please keep it in a safe place and change it when you get a chance.

    If you have any questions, please contact us at the following email address: {$support-email}

new-password-email-subject = New password

new-session-email-body =
    {-hello} @{$username},

    Someone has started a new session from:

    {$location}

    {-if-you-recognize-this-action}

    If not, please contact us at the following email address: {$support-email}

new-session-email-subject = New session started

password-changed-email-body =
    {-hello} @{$username},

    Your password has been changed.

    {-if-you-recognize-this-action}

    If not, please contact us at the following email address: {$support-email}

password-changed-email-subject = Password changed

welcome-email-body =
    {-hello} @{$username},

    {-welcome-to-bofe}

    If you have any questions, please contact us at the following email address: {$support-email}

welcome-email-subject = {-welcome-to-bofe}

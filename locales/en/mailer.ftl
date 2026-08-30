-hello = Hello
-welcome-to-bofe = Welcome to Bofe!

new-confirmation-email-body =
    {-hello} @{$username},

    Use this code to {$action ->
        [confirm_your_email] confirm your email
        [confirm_your_login] confirm your login
        [reset_your_password] reset your password
        *[other] {$action}
    }:

    {$code}

    If you don't recognize this action, you can ignore this message.

new-confirmation-email-subject = Confirmation code

new-session-email-body =
    {-hello} @{$username},

    Someone has started a new session from:

    {$location}

    If you recognize this action, you can ignore this message.

    If not, please contact us at the following email address: {$support-email}

new-session-email-subject = New session started

welcome-email-body =
    {-hello} @{$username},

    {-welcome-to-bofe}

    If you have any questions, please contact us at the following email address: {$support-email}

welcome-email-subject = {-welcome-to-bofe}
